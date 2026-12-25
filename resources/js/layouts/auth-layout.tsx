import { Link } from '@inertiajs/react';
import { LogInIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { Logo, Wordmark } from '@/components/logo';
import { Button } from '@/components/ui/button';
import { Card, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

type AuthCardProps = {
    title: string;
    /** Shows the logo at the top of the card. */
    logo?: boolean;
    /** Small line above the title, like the current step. */
    eyebrow?: ReactNode;
    icon?: ReactNode;
    description?: ReactNode;
    className?: string;
    children: ReactNode;
};

export function AuthCard({ title, logo, eyebrow, icon, description, className, children }: AuthCardProps) {
    return (
        <Card className={cn('w-full max-w-md', className)}>
            <CardHeader className="text-center">
                {logo && <Logo className="mx-auto mb-2 h-15" />}
                {icon && <div className="text-muted-foreground mb-2 flex justify-center">{icon}</div>}
                {eyebrow && (
                    <div className="text-muted-foreground flex items-center justify-center gap-1 text-xs font-medium">
                        {eyebrow}
                    </div>
                )}
                <CardTitle className="text-xl">{title}</CardTitle>
                {description && <CardDescription className="[&>p+p]:mt-2">{description}</CardDescription>}
            </CardHeader>
            {children}
        </Card>
    );
}

export function AuthShell({ className, children }: { className?: string; children: ReactNode }) {
    return (
        <div className={cn('bg-muted flex min-h-svh flex-col items-center justify-center p-6 md:p-10', className)}>
            {children}
        </div>
    );
}

/** The discreet link to the help about signing in, at the foot of the sign-in pages. */
export function SignInHelpLink() {
    const t = useTranslation();

    return (
        <Button variant="link" size="sm" className="text-muted-foreground" render={<Link href="/help/sign-in" />}>
            {t('login.help')}
        </Button>
    );
}

/** A page a signed-out visitor reads, like the help: the sign-in pages' background, with a way back to sign in. */
export function GuestLayout({ children }: { children: ReactNode }) {
    const t = useTranslation();

    return (
        <AuthShell className="justify-start">
            <div className="flex w-full max-w-prose flex-col gap-6">
                <header className="flex items-center justify-between gap-4">
                    <Link href="/help">
                        <Wordmark />
                    </Link>
                    <Button variant="outline" size="sm" render={<Link href="/login" />}>
                        <LogInIcon data-icon="inline-start" />
                        {t('nav.sign_in')}
                    </Button>
                </header>
                <main className="flex flex-col gap-6">{children}</main>
            </div>
        </AuthShell>
    );
}

export default function AuthLayout(props: AuthCardProps) {
    return (
        <AuthShell>
            <AuthCard {...props} />
        </AuthShell>
    );
}
