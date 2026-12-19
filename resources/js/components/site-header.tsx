import { Link, usePage } from '@inertiajs/react';

import { Logo } from '@/components/logo';
import { Button } from '@/components/ui/button';
import type { SharedProps } from '@/types';

/** The top bar of the public pages: landing and documentation. */
export function SiteHeader() {
    const { auth } = usePage<SharedProps>().props;

    return (
        <header className="mx-auto flex h-16 w-full max-w-6xl items-center justify-between px-6">
            <div className="flex items-center gap-8">
                <Link href="/">
                    <Logo className="text-lg" />
                </Link>
                <nav className="hidden items-center gap-6 text-sm text-muted-foreground sm:flex">
                    <Link href="/docs" className="hover:text-foreground">
                        Docs
                    </Link>
                    <a href="/#pricing" className="hover:text-foreground">
                        Pricing
                    </a>
                </nav>
            </div>
            <div className="flex items-center gap-2">
                {auth.user ? (
                    <Button asChild>
                        <Link href="/dashboard">Open monitor</Link>
                    </Button>
                ) : (
                    <>
                        <Button variant="ghost" asChild>
                            <Link href="/login">Sign in</Link>
                        </Button>
                        <Button asChild>
                            <Link href="/register">Get started</Link>
                        </Button>
                    </>
                )}
            </div>
        </header>
    );
}

export function SiteFooter() {
    const { name } = usePage<SharedProps>().props;

    return (
        <footer className="border-t">
            <div className="mx-auto flex max-w-6xl items-center justify-between px-6 py-8 text-sm text-muted-foreground">
                <Logo className="text-sm" markClassName="size-6" />
                <div className="flex items-center gap-6">
                    <Link href="/docs" className="hover:text-foreground">
                        Docs
                    </Link>
                    <span>
                        © {new Date().getFullYear()} {name}
                    </span>
                </div>
            </div>
        </footer>
    );
}
