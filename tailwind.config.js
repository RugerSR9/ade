/** @type {import('tailwindcss').Config} */
export default {
  darkMode: ["class", '[data-theme="dark"]'],
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        // VS Code-inspired semantic tokens, driven by CSS variables in globals.css
        bg: "var(--ade-bg)",
        "bg-elevated": "var(--ade-bg-elevated)",
        "bg-panel": "var(--ade-bg-panel)",
        "bg-hover": "var(--ade-bg-hover)",
        "bg-active": "var(--ade-bg-active)",
        border: "var(--ade-border)",
        fg: "var(--ade-fg)",
        "fg-muted": "var(--ade-fg-muted)",
        accent: "var(--ade-accent)",
        "accent-fg": "var(--ade-accent-fg)",
        success: "var(--ade-success)",
        warning: "var(--ade-warning)",
        danger: "var(--ade-danger)",
      },
      fontFamily: {
        sans: ["Segoe UI", "system-ui", "-apple-system", "sans-serif"],
        mono: ["Cascadia Code", "Consolas", "Menlo", "monospace"],
      },
      fontSize: {
        "2xs": "0.6875rem",
      },
    },
  },
  plugins: [],
};
