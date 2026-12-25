import { cn } from '@/lib/utils';

/**
 * The logo, in the color of the text. These are the shapes of `resources/logo/icon.svg` as paths rather than masks,
 * whose ids would clash with several logos on a page; `resources/views/offline.html` has the same. The shadow goes
 * under the O, or the background shows between them. The O's faint outline softens its steps on ordinary screens.
 */
export function Logo({ className }: { className?: string }) {
    return (
        <svg
            viewBox="108 76 296 360"
            fill="currentColor"
            aria-hidden="true"
            className={cn('shrink-0 overflow-visible', className)}
        >
            <path fillOpacity="0.45" d="M292.3 106.4A94 143 8 1 0 313.5 370.1A88 137 8 1 1 292.3 106.4Z" />
            <path
                fillRule="evenodd"
                stroke="currentColor"
                strokeOpacity="0.3"
                strokeWidth="1.1"
                vectorEffect="non-scaling-stroke"
                d="M299.5 81.3A144 180 14 1 0 212.5 430.7A144 180 14 1 0 299.5 81.3ZM293.5 112.6A88 137 8 1 0 255.4 383.9A88 137 8 1 0 293.5 112.6Z"
            />
        </svg>
    );
}

/**
 * The name, whose O is the logo. It is as high as the logo, and its baseline is that of “mnia”, 5 px above its bottom:
 * what sits beside it in an `items-baseline` row shares that line.
 */
export function Wordmark() {
    return (
        <span className="relative inline-block h-8 shrink-0 text-base leading-none font-semibold whitespace-nowrap">
            <span className="sr-only">Omnia</span>
            <Logo className="mr-[0.5px] inline h-8 align-[-5px]" />
            <span aria-hidden="true">mnia</span>
        </span>
    );
}
