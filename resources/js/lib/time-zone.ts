/** The browser's time zone, like `America/Toronto`, which the server needs for days and months (`tz`). */
export function browserTimeZone(): string {
    return Intl.DateTimeFormat().resolvedOptions().timeZone;
}
