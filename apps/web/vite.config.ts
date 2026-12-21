import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// Relative base so the static build works from any path, such as a GitHub Pages project site.
export default defineConfig({
  base: "./",
  plugins: [react()],
});
