import { defineConfig } from "vite";

// Sends /api/... to the backend, like nginx does in Docker. The browser then
// talks to a single address, so the backend does not need CORS.
const proxy = {
  "/api": {
    target: "http://localhost:3000",
    rewrite: (path: string) => path.replace(/^\/api/, ""),
  },
};

export default defineConfig({
  server: { proxy },
  preview: { proxy },
});
