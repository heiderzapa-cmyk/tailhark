import { Badge } from '@/components/ui/badge';
import { cn } from '@/lib/utils';
import type { Level } from '@/types';

const styles: Record<Level, string> = {
    info: 'border-sky-500/30 bg-sky-500/10 text-sky-700 dark:text-sky-300',
    warning: 'border-amber-500/30 bg-amber-500/10 text-amber-700 dark:text-amber-300',
    error: 'border-red-500/30 bg-red-500/10 text-red-700 dark:text-red-300',
    critical: 'border-red-700 bg-red-700 text-white',
};

export function LevelBadge({ level, className }: { level: Level; className?: string }) {
    return (
        <Badge variant="outline" className={cn('font-mono text-[11px] uppercase', styles[level], className)}>
            {level}
        </Badge>
    );
}
