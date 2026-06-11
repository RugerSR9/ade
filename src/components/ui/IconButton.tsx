import React from "react";
import { cn } from "@/lib/utils";

interface Props extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  active?: boolean;
  title: string;
}

export function IconButton({ active, className, ...props }: Props) {
  return (
    <button
      className={cn(
        "inline-flex items-center justify-center rounded p-1.5 text-fg-muted transition-colors hover:bg-bg-hover hover:text-fg",
        active && "bg-bg-active text-fg",
        className
      )}
      {...props}
    />
  );
}
