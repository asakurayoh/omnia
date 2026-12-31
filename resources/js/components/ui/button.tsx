import { cva, type VariantProps } from 'class-variance-authority';
import { Slot } from 'radix-ui';
import type { ComponentProps } from 'react';

import { cn } from '@/lib/utils';

const buttonVariants = cva(
    'inline-flex min-h-11 shrink-0 cursor-pointer items-center justify-center gap-2 rounded-md text-sm font-semibold disabled:pointer-events-none disabled:opacity-50 aria-disabled:cursor-default aria-disabled:[&_svg]:opacity-50 lg:min-h-9 [&_svg]:size-4 [&_svg]:shrink-0',
    {
        variants: {
            variant: {
                primary: 'bg-primary text-primary-foreground hover:bg-primary/90',
                outline: 'border bg-card hover:bg-background',
                ghost: 'hover:bg-foreground/5',
                destructive: 'bg-destructive text-card hover:bg-destructive/90',
            },
            size: {
                default: 'px-4 py-2',
                // In pixels: a larger text needs no wider button, and the header of a phone has no room for one.
                icon: 'min-w-[44px] lg:min-w-9',
            },
        },
        defaultVariants: { variant: 'primary', size: 'default' },
    },
);

interface Props extends ComponentProps<'button'>, VariantProps<typeof buttonVariants> {
    /** Gives the look of a button to the child, like a link. */
    asChild?: boolean;
}

export function Button({ className, variant, size, asChild = false, type = 'button', ...props }: Props) {
    const classes = cn(buttonVariants({ variant, size }), className);

    return asChild ? (
        <Slot.Root className={classes} {...props} />
    ) : (
        <button type={type} className={classes} {...props} />
    );
}
