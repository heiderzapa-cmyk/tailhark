export type Level = 'info' | 'warning' | 'error' | 'critical';

export const LEVELS: Level[] = ['info', 'warning', 'error', 'critical'];

export interface SharedProps {
    name: string;
    status: string | null;
    auth: { user: { id: number; name: string; email: string; plan: string; is_admin: boolean } | null };
    [key: string]: unknown;
}

export interface Project {
    id: number;
    name: string;
    slug: string;
    environment: string;
    is_active: boolean;
    created_at: string;
    updated_at: string;
}

export interface ProjectSummary extends Project {
    logs: number;
    errors: number;
    owner: string | null;
}

export const CHANNELS = ['webhook', 'slack', 'email'] as const;
export type Channel = (typeof CHANNELS)[number];

export const CHANNEL_LABELS: Record<Channel, string> = {
    webhook: 'Webhook (JSON)',
    slack: 'Slack',
    email: 'Email',
};

export interface Integration {
    id: number;
    name: string;
    channel: Channel;
    webhook_url: string | null;
    email: string | null;
    is_enabled: boolean;
    rules_count: number;
}

export type IntegrationOption = Pick<Integration, 'id' | 'name' | 'channel'>;

export interface AlertRule {
    id: number;
    project_id: number;
    name: string;
    level: Level;
    threshold_count: number;
    window_minutes: number;
    integration_id: number | null;
    channel: Channel;
    webhook_url: string | null;
    email: string | null;
    is_enabled: boolean;
}

export interface LogRow {
    id: number;
    project_id: number;
    project: string;
    level: Level;
    message: string;
    occurred_at: string;
}

export interface Bucket {
    at: number;
    info: number;
    warning: number;
    error: number;
    critical: number;
}

export interface Paginated<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
    prev_page_url: string | null;
    next_page_url: string | null;
}

export interface Plan {
    key: string;
    name: string;
    price_usd: number;
    max_projects: number | null;
    events_per_day: number;
    retention_days: number;
    channels: Channel[];
}

export interface ApiToken {
    id: number;
    name: string;
    last_used_at: string | null;
    created_at: string;
}
