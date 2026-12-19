import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// The admin SPA only, built into dist/admin, which the site serves at /admin.
// The site and its public pages are the workspace's (src/crates), and do not
// pass through here.
export default defineConfig({
  root: "src/web/admin",
  base: "/admin/",
  plugins: [react()],
  build: {
    outDir: "../../../dist/admin",
    emptyOutDir: true,
  },
  server: {
    proxy: {
      "/api": "http://localhost:3000",
      "/auth": "http://localhost:3000",
    },
  },
});
