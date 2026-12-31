/** Moves the focus to the content, when what had it may be gone. */
export function focusContent() {
    document.querySelector('main')?.focus({ preventScroll: true });
}
