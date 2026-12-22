/** Whether a number input of a form, by name or id, holds text it can't read, which it reports as empty. */
export function isUnreadable(inputs: HTMLFormControlsCollection, name: string): boolean {
    const input = inputs.namedItem(name);

    return input instanceof HTMLInputElement && input.validity.badInput;
}
