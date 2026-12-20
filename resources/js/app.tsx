import '../css/app.css';
import { createInertiaApp, router, socketId } from '@inertiajs/react';
import { configureEcho, echo } from '@laravel/echo-react';

import { realtimeEnabled } from '@/lib/realtime';

// Without a websocket key Echo throws on every Inertia request, which would block every form, so it is only wired up when configured.
if (realtimeEnabled) {
    configureEcho({
        broadcaster: 'reverb',
        namespace: false,
    });

    socketId.resolveUsing(() => echo().socketId());
}

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
