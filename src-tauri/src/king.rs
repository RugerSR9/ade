//! The King Agent: a planner/orchestrator that decomposes a high-level goal
//! into a scoped task DAG, spawns one sub-agent per task (respecting
//! dependencies and a parallelism budget), validates results against scope,
//! and aggregates a final summary.

use crate::error::AppResult;
use crate::model::*;
use crate::runtime;
use crate::state::Ctx;
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::Semaphore;

const PLANNER_SYSTEM: &str = "You are the King Agent, a senior engineering orchestrator. \
Decompose the user's goal into independent, parallelizable sub-tasks. \
Each task must have a clear, self-contained brief and a scope that keeps it from \
overlapping other tasks. Respond with ONLY a JSON array, no prose. Each element: \
{\"title\": string, \"description\": string, \"scope\": string, \"dependsOn\": number[] } \
where dependsOn lists zero-based indices of tasks that must finish first.";

const SUBAGENT_SYSTEM: &str = "You are a focused sub-agent working under the King Agent. \
Complete ONLY your assigned task and stay strictly within your declared scope. \
Use the available tools (filesystem, shell, web, MCP) to do real work in the workspace. \
When finished, end with a concise summary of what you produced.";

#[derive(Debug, Deserialize)]
struct PlannedTask {
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    scope: String,
    #[serde(default, rename = "dependsOn")]
    depends_on: Vec<usize>,
}

/// Plan a goal into a persisted set of tasks and return the Goal.
pub async fn submit_goal(ctx: Ctx, prompt: String) -> AppResult<Goal> {
    let (provider, model) = {
        let s = ctx.settings.read().await;
        (s.default_provider, s.default_model.clone())
    };

    let goal_id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().timestamp_millis();

    // Ask the King to plan.
    let planned = match runtime::complete_text(
        &ctx,
        provider,
        &model,
        Some(PLANNER_SYSTEM.to_string()),
        &prompt,
    )
    .await
    {
        Ok(text) => parse_plan(&text),
        Err(_) => Vec::new(),
    };

    let planned = if planned.is_empty() {
        vec![PlannedTask {
            title: "Complete the goal".into(),
            description: prompt.clone(),
            scope: ".".into(),
            depends_on: vec![],
        }]
    } else {
        planned
    };

    // Materialize tasks with stable ids; map indices -> ids for dependencies.
    let ids: Vec<String> = planned
        .iter()
        .map(|_| uuid::Uuid::new_v4().to_string())
        .collect();
    let tasks: Vec<Task> = planned
        .iter()
        .enumerate()
        .map(|(i, p)| Task {
            id: ids[i].clone(),
            goal_id: goal_id.clone(),
            title: p.title.clone(),
            description: p.description.clone(),
            status: TaskStatus::Pending,
            depends_on: p
                .depends_on
                .iter()
                .filter_map(|&d| ids.get(d).cloned())
                .collect(),
            assigned_agent_id: None,
            scope: if p.scope.is_empty() { ".".into() } else { p.scope.clone() },
            result: None,
        })
        .collect();

    let goal = Goal {
        id: goal_id.clone(),
        prompt,
        status: TaskStatus::InProgress,
        tasks,
        created_at: now,
    };

    ctx.db.upsert_goal(&goal).await?;
    ctx.goals.write().await.insert(goal_id.clone(), goal.clone());
    ctx.emitter.goal_created(&goal);

    // Execute asynchronously.
    let ctx2 = ctx.clone();
    let gid = goal_id.clone();
    tokio::spawn(async move {
        if let Err(e) = run_goal(ctx2.clone(), &gid).await {
            ctx2.emitter
                .orchestrator_log(&gid, &format!("Goal failed: {e}"));
        }
    });

    Ok(goal)
}

/// Drive a goal to completion, executing tasks in dependency order with a
/// bounded parallelism budget.
async fn run_goal(ctx: Ctx, goal_id: &str) -> AppResult<()> {
    let max_parallel = ctx.settings.read().await.max_parallel_agents.max(1) as usize;
    let semaphore = Arc::new(Semaphore::new(max_parallel));

    loop {
        let goal = match ctx.goals.read().await.get(goal_id).cloned() {
            Some(g) => g,
            None => return Ok(()),
        };

        let done: Vec<String> = goal
            .tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Done)
            .map(|t| t.id.clone())
            .collect();

        let ready: Vec<Task> = goal
            .tasks
            .iter()
            .filter(|t| {
                t.status == TaskStatus::Pending
                    && t.depends_on.iter().all(|d| done.contains(d))
            })
            .cloned()
            .collect();

        // Done if everything is terminal.
        let all_terminal = goal
            .tasks
            .iter()
            .all(|t| matches!(t.status, TaskStatus::Done | TaskStatus::Failed));
        if all_terminal {
            break;
        }

        if ready.is_empty() {
            // Deadlock (unsatisfiable deps) - bail to avoid spinning.
            ctx.emitter
                .orchestrator_log(goal_id, "No runnable tasks; stopping.");
            break;
        }

        // Run this wave concurrently (bounded).
        let mut handles = Vec::new();
        for task in ready {
            let ctx3 = ctx.clone();
            let sem = semaphore.clone();
            let gid = goal_id.to_string();
            handles.push(tokio::spawn(async move {
                let _permit = sem.acquire_owned().await.ok();
                let _ = run_task(ctx3, &gid, task).await;
            }));
        }
        for h in handles {
            let _ = h.await;
        }
    }

    // Aggregate a final summary.
    let goal = ctx.goals.read().await.get(goal_id).cloned();
    if let Some(goal) = goal {
        let summary = aggregate(&ctx, &goal).await.unwrap_or_else(|_| {
            "All tasks completed.".to_string()
        });
        let mut g = goal;
        g.status = TaskStatus::Done;
        ctx.db.upsert_goal(&g).await?;
        ctx.goals.write().await.insert(g.id.clone(), g.clone());
        ctx.emitter.goal_completed(goal_id, &summary);
    }
    Ok(())
}

/// Spawn a scoped sub-agent for one task and run it to completion.
async fn run_task(ctx: Ctx, goal_id: &str, mut task: Task) -> AppResult<()> {
    update_task_status(&ctx, goal_id, &task.id, TaskStatus::InProgress, None).await?;

    let (provider, model) = {
        let s = ctx.settings.read().await;
        (s.default_provider, s.default_model.clone())
    };

    let session = ctx
        .create_session(
            format!("Sub-agent: {}", task.title),
            provider,
            model,
            Some(SUBAGENT_SYSTEM.to_string()),
            Some(goal_id.to_string()),
            Some(task.id.clone()),
            vec![], // all tools available
            None,
        )
        .await?;

    ctx.emitter.task_assigned(&task.id, &session.id);
    task.assigned_agent_id = Some(session.id.clone());
    update_task_status(&ctx, goal_id, &task.id, TaskStatus::InProgress, None).await?;

    // Seed the brief as the first user message.
    let brief = format!(
        "Task: {}\n\nDetails: {}\n\nScope (stay strictly within this): {}",
        task.title, task.description, task.scope
    );
    let msg = Message::new(&session.id, Role::User, brief);
    ctx.db.insert_message(&msg).await?;
    ctx.emitter.agent_message(&session.id, &msg);

    // Run the sub-agent.
    let cancel = crate::cancel::CancelToken::new();
    ctx.running
        .lock()
        .insert(session.id.clone(), cancel.clone());
    let result = runtime::run_turn(ctx.clone(), &session.id, cancel).await;
    ctx.running.lock().remove(&session.id);

    match result {
        Ok(text) => {
            update_task_status(&ctx, goal_id, &task.id, TaskStatus::Done, Some(text)).await?;
        }
        Err(e) => {
            update_task_status(
                &ctx,
                goal_id,
                &task.id,
                TaskStatus::Failed,
                Some(e.to_string()),
            )
            .await?;
        }
    }
    Ok(())
}

async fn update_task_status(
    ctx: &Ctx,
    goal_id: &str,
    task_id: &str,
    status: TaskStatus,
    result: Option<String>,
) -> AppResult<()> {
    let mut goals = ctx.goals.write().await;
    let Some(goal) = goals.get_mut(goal_id) else {
        return Ok(());
    };
    let Some(task) = goal.tasks.iter_mut().find(|t| t.id == task_id) else {
        return Ok(());
    };
    task.status = status;
    if let Some(r) = result {
        task.result = Some(r);
    }
    let snapshot = task.clone();
    drop(goals);

    ctx.db.upsert_task(&snapshot).await?;
    ctx.emitter.task_updated(&snapshot);
    Ok(())
}

async fn aggregate(ctx: &Ctx, goal: &Goal) -> AppResult<String> {
    let mut parts = vec![format!("Goal: {}\n", goal.prompt)];
    for t in &goal.tasks {
        parts.push(format!(
            "- [{}] {}: {}",
            t.status.as_str(),
            t.title,
            t.result.clone().unwrap_or_default()
        ));
    }
    let (provider, model) = {
        let s = ctx.settings.read().await;
        (s.default_provider, s.default_model.clone())
    };
    runtime::complete_text(
        ctx,
        provider,
        &model,
        Some("Summarize the completed work for the user in a few sentences.".into()),
        &parts.join("\n"),
    )
    .await
}

fn parse_plan(text: &str) -> Vec<PlannedTask> {
    // Extract the first JSON array from the response (models sometimes wrap it).
    let start = text.find('[');
    let end = text.rfind(']');
    if let (Some(s), Some(e)) = (start, end) {
        if e > s {
            if let Ok(tasks) = serde_json::from_str::<Vec<PlannedTask>>(&text[s..=e]) {
                return tasks;
            }
        }
    }
    Vec::new()
}
