import { Dialog } from 'radix-ui';

/** Dims the page behind a dialog or a panel. */
export function Overlay() {
    return <Dialog.Overlay className="fixed inset-0 z-50 bg-overlay" />;
}
