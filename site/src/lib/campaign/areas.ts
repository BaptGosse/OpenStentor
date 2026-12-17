/** The areas of the test book, one for each file of `docs/tests/`, by the number at the start of its name. */
export const AREAS = ['01', '02', '03', '04', '05', '06', '07', '08', '09', '10', '11', '12', '13', '14', '15', '16', '19', '20', '21'] as const;
export type AreaId = (typeof AREAS)[number];

export const isArea = (value: string): value is AreaId => (AREAS as readonly string[]).includes(value);
