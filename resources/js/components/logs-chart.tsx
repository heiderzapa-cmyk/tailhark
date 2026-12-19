import { Bar, BarChart, CartesianGrid, XAxis, YAxis } from 'recharts';

import {
    type ChartConfig,
    ChartContainer,
    ChartLegend,
    ChartLegendContent,
    ChartTooltip,
    ChartTooltipContent,
} from '@/components/ui/chart';
import type { Bucket } from '@/types';

const config = {
    info: { label: 'Info', color: 'var(--chart-1)' },
    warning: { label: 'Warning', color: 'var(--chart-2)' },
    error: { label: 'Error', color: 'var(--chart-3)' },
    critical: { label: 'Critical', color: 'var(--chart-4)' },
} satisfies ChartConfig;

const hour = (seconds: number) =>
    new Date(seconds * 1000).toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' });

export function LogsChart({ series }: { series: Bucket[] }) {
    return (
        <ChartContainer config={config} className="h-64 w-full">
            <BarChart data={series} margin={{ left: -16, right: 4 }}>
                <CartesianGrid vertical={false} />
                <XAxis
                    dataKey="at"
                    tickLine={false}
                    axisLine={false}
                    tickMargin={8}
                    minTickGap={24}
                    tickFormatter={hour}
                />
                <YAxis tickLine={false} axisLine={false} allowDecimals={false} width={48} />
                <ChartTooltip
                    content={<ChartTooltipContent labelFormatter={(_, items) => hour(Number(items[0]?.payload?.at))} />}
                />
                <ChartLegend content={<ChartLegendContent />} />
                <Bar dataKey="info" stackId="a" fill="var(--color-info)" />
                <Bar dataKey="warning" stackId="a" fill="var(--color-warning)" />
                <Bar dataKey="error" stackId="a" fill="var(--color-error)" />
                <Bar dataKey="critical" stackId="a" fill="var(--color-critical)" radius={[3, 3, 0, 0]} />
            </BarChart>
        </ChartContainer>
    );
}
