/** True when the build knows its websocket server; set `VITE_REVERB_APP_KEY` before `npm run build`. */
export const realtimeEnabled = Boolean(import.meta.env.VITE_REVERB_APP_KEY);
