import { cn } from '@/lib/utils';

/** "Omnia", whose O is the logo. The baseline of the text is 5 px above the bottom of the logo. */
export function Wordmark({ className }: { className?: string }) {
    return (
        <span className={cn('inline-flex items-baseline', className)}>
            <span className="sr-only">Omnia</span>
            <svg viewBox="108 76 296 360" fill="currentColor" aria-hidden="true" className="-mb-[5px] h-8 w-auto">
                <path fillOpacity="0.45" d="M292.3 106.4A94 143 8 1 0 313.5 370.1A88 137 8 1 1 292.3 106.4Z" />
                <path
                    fillRule="evenodd"
                    d="M299.5 81.3A144 180 14 1 0 212.5 430.7A144 180 14 1 0 299.5 81.3ZM293.5 112.6A88 137 8 1 0 255.4 383.9A88 137 8 1 0 293.5 112.6Z"
                />
            </svg>
            <span aria-hidden="true" className="text-base leading-none font-semibold">
                mnia
            </span>
        </span>
    );
}
