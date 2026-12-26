/** The shortest swipe, in pixels. */
const shortest = 40;

/** Where a finger went, from its first point to its last: a step to the previous or the next image, or none. */
export function swipeStep(from: { x: number; y: number }, to: { x: number; y: number }): -1 | 0 | 1 {
    const [across, down] = [to.x - from.x, to.y - from.y];
    if (Math.abs(across) < shortest || Math.abs(across) < Math.abs(down) * 1.5) return 0;

    // The next image comes from the right, so the finger goes to the left.
    return across < 0 ? 1 : -1;
}
