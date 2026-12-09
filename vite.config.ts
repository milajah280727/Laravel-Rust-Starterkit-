import { defineConfig, lazyPlugins } from 'vite-plus';
import laravel from 'laravel-vite-plugin';
import inertia from '@inertiajs/vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';
// import { wgslVitePlugin } from '@vgpu/wgsl/loader-vite'; // <-- Biarkan dinonaktifkan
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import dotenv from 'dotenv';

// 1. Dapatkan direktori dari file ini (lokasi proyek)
const __dirname = path.dirname(fileURLToPath(import.meta.url));

// 2. Muat file .env dari root proyek secara eksplisit
dotenv.config({ path: path.resolve(__dirname, '.env') });

// (Opsional) Cek di terminal apakah APP_URL terbaca
console.log('✅ APP_URL dari .env:', process.env.APP_URL);

export default defineConfig({
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
            detectTls: false,
        }),
        inertia(),
        react(),
        tailwindcss(),
        // wgslVitePlugin(), // <-- Biarkan dinonaktifkan
    ]),
    resolve: {
        alias: {
            '@': path.resolve(__dirname, './resources/js'),
        },
    },
    server: {
        host: '127.0.0.1', // Samakan dengan host Laravel
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});