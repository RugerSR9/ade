import React from "react";

interface Props {
  children: React.ReactNode;
}

interface State {
  error: Error | null;
  info: React.ErrorInfo | null;
}

/**
 * Root error boundary. Without this, any render-time exception unmounts the
 * entire React tree and the window goes completely blank. Instead we catch the
 * error, keep the chrome of the app intact, and surface the message + stack so
 * the failure is diagnosable rather than a silent white screen.
 */
export class ErrorBoundary extends React.Component<Props, State> {
  constructor(props: Props) {
    super(props);
    this.state = { error: null, info: null };
  }

  static getDerivedStateFromError(error: Error): Partial<State> {
    return { error };
  }

  componentDidCatch(error: Error, info: React.ErrorInfo) {
    this.setState({ info });
    console.error("ADE render error:", error, info.componentStack);
  }

  private reset = () => this.setState({ error: null, info: null });

  render() {
    const { error, info } = this.state;
    if (!error) return this.props.children;

    return (
      <div className="flex h-full flex-col items-center justify-center gap-4 bg-bg p-8 text-fg">
        <div className="w-full max-w-2xl rounded-lg border border-danger/40 bg-bg-elevated p-5">
          <div className="mb-1 text-sm font-semibold text-danger">
            Something went wrong
          </div>
          <p className="mb-3 text-xs text-fg-muted">
            ADE hit an unexpected error while rendering. The details below should
            help pinpoint the cause.
          </p>
          <pre className="allow-select max-h-64 overflow-auto rounded border border-border bg-bg-panel p-3 text-2xs leading-relaxed text-danger">
            {error.message}
            {error.stack ? `\n\n${error.stack}` : ""}
            {info?.componentStack
              ? `\n\nComponent stack:${info.componentStack}`
              : ""}
          </pre>
          <div className="mt-4 flex justify-end gap-2">
            <button
              onClick={() => window.location.reload()}
              className="rounded border border-border px-3 py-1.5 text-xs text-fg-muted hover:text-fg"
            >
              Reload app
            </button>
            <button
              onClick={this.reset}
              className="rounded bg-accent px-3 py-1.5 text-xs text-accent-fg"
            >
              Try again
            </button>
          </div>
        </div>
      </div>
    );
  }
}
