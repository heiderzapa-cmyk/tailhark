import { Form, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { AuthLayout } from '@/components/auth-layout';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';

export default function Login() {
    return (
        <AuthLayout
            title="Sign in"
            description="Enter your credentials to open the monitor."
            heading="Know what your app is doing, as it happens."
        >
            <Form action="/login" method="post" resetOnSuccess={['password']} className="space-y-4">
                {({ errors, processing }) => (
                    <>
                        <div className="space-y-2">
                            <Label htmlFor="email">Email</Label>
                            <Input id="email" name="email" type="email" autoComplete="email" autoFocus required />
                            {errors.email && <p className="text-sm text-destructive">{errors.email}</p>}
                        </div>
                        <div className="space-y-2">
                            <Label htmlFor="password">Password</Label>
                            <Input
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                            />
                            {errors.password && <p className="text-sm text-destructive">{errors.password}</p>}
                        </div>
                        <label className="flex items-center gap-2 text-sm">
                            <input type="checkbox" name="remember" value="1" className="size-4 rounded border-input" />
                            Remember me
                        </label>
                        <Button type="submit" className="w-full" disabled={processing}>
                            {processing ? 'Signing in…' : 'Sign in'}
                        </Button>
                    </>
                )}
            </Form>
            <p className="mt-4 text-center text-sm text-muted-foreground">
                New here?{' '}
                <Link href="/register" className="font-medium text-foreground hover:underline">
                    Create an account
                </Link>
            </p>
        </AuthLayout>
    );
}
