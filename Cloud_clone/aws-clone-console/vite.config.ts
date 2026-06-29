import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'

export default defineConfig({
  plugins: [react(), tailwindcss()],
  server: {
    port: 5173,
    proxy: {
      '/api/v1/iam': {
        target: 'http://localhost:3001',
        changeOrigin: true,
      },
      '/api/v1/s3': {
        target: 'http://localhost:3006',
        changeOrigin: true,
      },
    },
  },
})
