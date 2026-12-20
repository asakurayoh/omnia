/** The `honeypot` prop of a page whose form posts to a route behind the `protect_against_spam` middleware. */
export type Honeypot = {
    enabled: boolean;
    name_field: string;
    timing_field: string;
    token: string;
};

/**
 * A trap people never see or fill, and a token proving the form came from the page:
 * bots that fill every field or post directly are sent back without effect.
 */
export function HoneypotFields({ honeypot }: { honeypot: Honeypot }) {
    if (!honeypot.enabled) {
        return null;
    }

    return (
        <div hidden aria-hidden="true">
            <input type="text" name={honeypot.name_field} defaultValue="" autoComplete="off" tabIndex={-1} />
            <input type="hidden" name={honeypot.timing_field} value={honeypot.token} />
        </div>
    );
}
