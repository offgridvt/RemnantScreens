import { defineConfig } from "vite";

// The pages: the studio (operator) window, the sanctuary output window, the
// remote control page that the app serves to a phone or tablet, and (0.10.0)
// the speaker view (a window on a third display, or a page on a tablet) and
// the words on phones page.
// Tauri loads them from dist/ in builds and from the dev server in `npm run tauri dev`.
export default defineConfig({
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: {
    // Safari's engine on macOS, Edge's (WebView2) on Windows.
    target: ["safari15", "edge100"],
    outDir: "dist",
    rollupOptions: {
      input: {
        studio: "index.html",
        output: "output.html",
        // The remote control page for a phone, served by the app itself.
        remote: "remote.html",
        speaker: "speaker.html",
        words: "words.html",
      },
    },
  },
});
