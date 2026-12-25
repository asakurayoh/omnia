import * as RadioPrimitive from '@ui-sdk/react/radio';
import * as React from 'react';

import { cn } from '@/lib/utils';

function RadioGroup<T extends string = string>({
    className,
    ...props
}: Omit<React.ComponentProps<typeof RadioPrimitive.RadioGroup<T>>, 'className'> & {
    className?: string;
}) {
    return <RadioPrimitive.RadioGroup<T> className={cn('grid gap-3', className)} {...props} />;
}

function RadioGroupItem({
    className,
    ...props
}: Omit<React.ComponentProps<typeof RadioPrimitive.Radio>, 'className' | 'children'> & {
    className?: string;
}) {
    return (
        <RadioPrimitive.Radio
            className={cn(
                'border-input data-checked:border-primary focus-visible:border-ring focus-visible:ring-ring/50 dark:bg-input/30 flex size-4 shrink-0 items-center justify-center rounded-full border shadow-xs transition-[color,box-shadow] outline-none focus-visible:ring-[3px] disabled:cursor-not-allowed disabled:opacity-50',
                className,
            )}
            {...props}
        >
            <RadioPrimitive.RadioIndicator className="bg-primary size-2 rounded-full" />
        </RadioPrimitive.Radio>
    );
}

export { RadioGroup, RadioGroupItem };
