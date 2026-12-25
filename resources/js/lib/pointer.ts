/** Whether a mouse or a trackpad points at the page, so that focusing a field opens no keyboard over it. */
export function hasFinePointer(): boolean {
    return window.matchMedia('(pointer: fine)').matches;
}
