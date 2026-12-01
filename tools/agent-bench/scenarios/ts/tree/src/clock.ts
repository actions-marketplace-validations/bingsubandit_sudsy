/** The one place that reads the system clock; tests replace `clock.now`. */
export const clock = { now: (): Date => new Date(Date.now()) };
