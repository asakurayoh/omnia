import type { ReactNode } from 'react';

import { Card, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { cn } from '@/lib/utils';

type AuthCardProps = {
    title: string;
    /** Small line above the title, like the current step. */
    eyebrow?: ReactNode;
    icon?: ReactNode;
    description?: ReactNode;
    className?: string;
    children: ReactNode;
};

export function AuthCard({ title, eyebrow, icon, description, className, children }: AuthCardProps) {
    return (
        <Card className={cn('w-full max-w-md', className)}>
            <CardHeader className="text-center">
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

export function AuthShell({ children }: { children: ReactNode }) {
    return <div className="bg-muted flex min-h-svh flex-col items-center justify-center p-6 md:p-10">{children}</div>;
}

export default function AuthLayout(props: AuthCardProps) {
    return (
        <AuthShell>
            <AuthCard {...props} />
        </AuthShell>
    );
}
