import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
export default defineConfig({
  plugins: [vue()],
  clearScreen: false,
  server: {
    port: 14200,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
});
