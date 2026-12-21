import * as AlertDialogPrimitive from '@ui-sdk/react/alert-dialog';
import * as React from 'react';

import { cn } from '@/lib/utils';

const AlertDialog = AlertDialogPrimitive.AlertDialog;

const AlertDialogTrigger = AlertDialogPrimitive.AlertDialogTrigger;

const AlertDialogClose = AlertDialogPrimitive.AlertDialogClose;

function AlertDialogContent({
    className,
    backdropClassName,
    children,
    ...props
}: Omit<React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogContent>, 'className' | 'children'> & {
    className?: string;
    backdropClassName?: string;
    children?: React.ReactNode;
}) {
    return (
        <>
            <AlertDialogPrimitive.AlertDialogBackdrop
                className={cn(
                    'data-open:animate-in data-closed:animate-out data-closed:fill-mode-forwards data-closed:fade-out-0 data-open:fade-in-0 fixed inset-0 z-50 m-0 bg-black/50 backdrop-blur-sm duration-200',
                    backdropClassName,
                )}
            />
            <AlertDialogPrimitive.AlertDialogContent
                className={cn(
                    'bg-background data-open:animate-in data-closed:animate-out data-closed:fill-mode-forwards data-closed:fade-out-0 data-open:fade-in-0 data-closed:zoom-out-95 data-open:zoom-in-95 fixed top-[50%] left-[50%] z-50 grid w-full max-w-[calc(100%-2rem)] translate-x-[-50%] translate-y-[-50%] gap-4 rounded-lg border p-5 shadow-lg duration-200 sm:max-w-lg',
                    className,
                )}
                {...props}
            >
                {children}
            </AlertDialogPrimitive.AlertDialogContent>
        </>
    );
}

function AlertDialogHeader({ className, ...props }: React.ComponentProps<'div'>) {
    return (
        <div data-slot="alert-dialog-header" className={cn('flex flex-col gap-2 text-left', className)} {...props} />
    );
}

function AlertDialogFooter({ className, ...props }: React.ComponentProps<'div'>) {
    return (
        <div
            data-slot="alert-dialog-footer"
            className={cn('flex flex-col-reverse gap-2 sm:flex-row sm:justify-end', className)}
            {...props}
        />
    );
}

function AlertDialogTitle({
    className,
    ...props
}: Omit<React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogTitle>, 'className'> & {
    className?: string;
}) {
    return (
        <AlertDialogPrimitive.AlertDialogTitle
            className={cn('text-lg leading-none font-semibold', className)}
            {...props}
        />
    );
}

function AlertDialogDescription({
    className,
    ...props
}: Omit<React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogDescription>, 'className'> & {
    className?: string;
}) {
    return (
        <AlertDialogPrimitive.AlertDialogDescription
            className={cn('text-muted-foreground text-sm', className)}
            {...props}
        />
    );
}

export {
    AlertDialog,
    AlertDialogClose,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
};
