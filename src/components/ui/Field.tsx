import React from "react";
import { cn } from "@/lib/utils";

export function Field({
  label,
  hint,
  children,
}: {
  label: string;
  hint?: string;
  children: React.ReactNode;
}) {
  return (
    <label className="mb-3 block">
      <div className="mb-1 text-xs font-medium text-fg-muted">{label}</div>
      {children}
      {hint && <div className="mt-1 text-2xs text-fg-muted">{hint}</div>}
    </label>
  );
}

export const inputClass =
  "w-full rounded border border-border bg-bg px-2.5 py-1.5 text-[13px] text-fg outline-none focus:border-accent";

export function TextInput(
  props: React.InputHTMLAttributes<HTMLInputElement>
) {
  return <input {...props} className={cn(inputClass, props.className)} />;
}

export function Select(
  props: React.SelectHTMLAttributes<HTMLSelectElement>
) {
  return <select {...props} className={cn(inputClass, props.className)} />;
}
