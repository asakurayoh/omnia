import { bindPersistentLayer } from '@ui-sdk/core';
import { type ReactNode, useEffect, useRef } from 'react';

/**
 * Keeps its children above every dialog, not blurred, and usable while one is open, without closing it: the wrapper UI
 * SDK documents for overlays from other code. The classes take the browser's popover box off the wrapper, so the
 * children keep their own fixed position.
 */
export function AboveModals({ children }: { children: ReactNode }) {
    const ref = useRef<HTMLDivElement>(null);

    useEffect(() => {
        const wrapper = ref.current!;
        wrapper.showPopover();
        const release = bindPersistentLayer(wrapper);

        return () => {
            release();
            wrapper.hidePopover();
        };
    }, []);

    return (
        <div ref={ref} popover="manual" className="inset-auto m-0 size-0 overflow-visible border-0 bg-transparent p-0">
            {children}
        </div>
    );
}
