import { ChevronLeftIcon, ChevronRightIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { Button } from '@/components/ui/button';

type Step = { label: string; disabled: boolean; onClick: () => void };

/** The top of what chooses a part of a date: what it shows, between the arrows to what comes before and after. */
export function DateSteps({ previous, next, children }: { previous: Step; next: Step; children: ReactNode }) {
    return (
        <div className="flex items-center justify-between gap-1">
            <StepButton {...previous} icon={<ChevronLeftIcon />} />
            <div className="flex min-w-0 items-center gap-1">{children}</div>
            <StepButton {...next} icon={<ChevronRightIcon />} />
        </div>
    );
}

function StepButton({ label, icon, ...props }: Step & { icon: ReactNode }) {
    return (
        <Button type="button" variant="ghost" size="icon" aria-label={label} className="size-8" {...props}>
            {icon}
        </Button>
    );
}
