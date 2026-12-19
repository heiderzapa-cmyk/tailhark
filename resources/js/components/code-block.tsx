import { Check, Copy } from 'lucide-react';
import { useState } from 'react';

import { cn } from '@/lib/utils';

export function CodeBlock({ code, className }: { code: string; className?: string }) {
    const [copied, setCopied] = useState(false);

    const copy = async () => {
        await navigator.clipboard.writeText(code);
        setCopied(true);
        setTimeout(() => setCopied(false), 1500);
    };

    return (
        <div className={cn('group relative rounded-lg border bg-brand-ink text-white', className)}>
            <button
                type="button"
                onClick={copy}
                aria-label="Copy code"
                className="absolute top-2.5 right-2.5 rounded-md p-1.5 text-white/40 opacity-0 transition hover:bg-white/10 hover:text-white group-hover:opacity-100 focus-visible:opacity-100"
            >
                {copied ? <Check className="size-4" /> : <Copy className="size-4" />}
            </button>
            <pre className="overflow-x-auto p-4 font-mono text-[13px] leading-relaxed">
                <code>{code}</code>
            </pre>
        </div>
    );
}

/** The same example in several languages, one tab each. */
export function CodeTabs({ examples }: { examples: Record<string, string> }) {
    const labels = Object.keys(examples);
    const [active, setActive] = useState(labels[0]);

    return (
        <div>
            <div className="mb-2 flex gap-1" role="tablist">
                {labels.map((label) => (
                    <button
                        key={label}
                        type="button"
                        role="tab"
                        aria-selected={label === active}
                        onClick={() => setActive(label)}
                        className={cn(
                            'rounded-md px-3 py-1 text-sm font-medium transition-colors',
                            label === active
                                ? 'bg-accent text-accent-foreground'
                                : 'text-muted-foreground hover:text-foreground',
                        )}
                    >
                        {label}
                    </button>
                ))}
            </div>
            <CodeBlock code={examples[active]} />
        </div>
    );
}
