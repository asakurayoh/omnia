/** A name lowered to sit inside a sentence, except an acronym like "DVD". */
export function lowercaseName(name: string): string {
    return /^.\p{Lu}/u.test(name) ? name : name.charAt(0).toLowerCase() + name.slice(1);
}

export function capitalize(text: string): string {
    return text.charAt(0).toUpperCase() + text.slice(1);
}
