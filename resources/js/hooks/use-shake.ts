import { useState } from 'react';

/** Shake an element once, to show that an action failed. Spread the result on the element and call `shake()`. */
export function useShake() {
    const [shaking, setShaking] = useState(false);

    return {
        shake: () => setShaking(true),
        className: shaking ? 'animate-shake' : undefined,
        onAnimationEnd: () => setShaking(false),
    };
}
