import { router, usePage, usePoll } from '@inertiajs/react';
import { useConnectionStatus, useEcho } from '@laravel/echo-react';
import { useEffect, useRef, useState } from 'react';

import { realtimeEnabled } from '@/lib/realtime';
import type { SharedProps } from '@/types';

interface MonitorEvent {
    project_id: number;
}

const REFRESH_DELAY_MS = 800;
const FALLBACK_POLL_MS = 15000;

type LiveStatus = ReturnType<typeof useConnectionStatus> | 'polling';

/** Without a websocket server the page simply refreshes itself every few seconds. */
function usePollingMonitor(only: string[]) {
    const [enabled, setEnabled] = useState(true);
    const { start, stop } = usePoll(FALLBACK_POLL_MS, { only }, { autoStart: false });

    useEffect(() => {
        if (enabled) start();
        else stop();
    }, [enabled, start, stop]);

    return { enabled, toggle: () => setEnabled((value) => !value), status: 'polling' as LiveStatus };
}

/**
 * Refreshes the given Inertia props whenever the server broadcasts new logs or alerts.
 * While the websocket is down it falls back to slow polling so the page never goes stale.
 */
function useRealtimeMonitor(only: string[], projectId?: number | null) {
    const userId = usePage<SharedProps>().props.auth.user?.id;
    const [enabled, setEnabled] = useState(true);
    const status = useConnectionStatus();
    const connected = status === 'connected';

    const latest = useRef({ enabled, projectId, only });
    latest.current = { enabled, projectId, only };
    const timer = useRef<number | null>(null);

    useEcho<MonitorEvent>(`monitor.${userId}`, ['LogsIngested', 'AlertFired'], (event) => {
        const { enabled, projectId, only } = latest.current;
        if (!enabled || timer.current !== null) return;
        if (projectId && event.project_id !== projectId) return;

        // Events arrive in bursts, so coalesce them into one reload.
        timer.current = window.setTimeout(() => {
            timer.current = null;
            router.reload({ only });
        }, REFRESH_DELAY_MS);
    });

    const { start, stop } = usePoll(FALLBACK_POLL_MS, { only }, { autoStart: false });

    useEffect(() => {
        if (enabled && !connected) start();
        else stop();
    }, [enabled, connected, start, stop]);

    useEffect(
        () => () => {
            if (timer.current !== null) window.clearTimeout(timer.current);
        },
        [],
    );

    return { enabled, toggle: () => setEnabled((value) => !value), status: status as LiveStatus };
}

export const useLiveMonitor = realtimeEnabled
    ? useRealtimeMonitor
    : (only: string[], _projectId?: number | null) => usePollingMonitor(only);
