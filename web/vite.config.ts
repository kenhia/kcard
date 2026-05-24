import { sveltekit } from "@sveltejs/kit/vite";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [tailwindcss(), sveltekit()],
  test: {
    environment: "jsdom",
    include: ["src/**/*.{test,spec}.{js,ts}"],
  },
  server: {
    port: 5173,
    proxy: {
      "/api": {
        target: process.env.KCARD_API ?? "http://localhost:8080",
        changeOrigin: true,
      },
    },
  },
});
