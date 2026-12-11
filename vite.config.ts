/// <reference types="vitest/config" />
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { resolve } from "node:path";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  // Để test đọc được nội dung CSS (src/standards.test.ts).
  test: { css: true },
  server: { port: 1420, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
  build: {
    target: "es2022",
    rollupOptions: {
      input: {
        calendar: resolve(import.meta.dirname, "calendar.html"),
        tearoff: resolve(import.meta.dirname, "tearoff.html"),
        reminder: resolve(import.meta.dirname, "reminder.html"),
        clock: resolve(import.meta.dirname, "clock.html"),
        settings: resolve(import.meta.dirname, "settings.html"),
        alarm: resolve(import.meta.dirname, "alarm.html"),
      },
    },
  },
});
