import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';
import { resolve } from 'node:path';

export default defineConfig({
  plugins: [vue()],
  base: './',
  publicDir: 'public',
  build: {
    outDir: '../frontend',
    emptyOutDir: true,
    target: 'es2022',
    rollupOptions: {
      input: {
        studio: resolve(__dirname, 'studio.html'),
        audience: resolve(__dirname, 'audience.html'),
        identify: resolve(__dirname, 'identify.html'),
      },
      // Runtime-staged offline CodeMirror 6 and shared site/live modules live under /staged/
      external: (id) => id.startsWith('/staged/'),
    },
  },
});
