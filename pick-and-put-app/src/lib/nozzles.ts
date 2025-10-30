export const NOZZLE_AMOUNT = 8;
export const NOZZLE_OPTIONS = repeat(NOZZLE_AMOUNT).map((i) => ({
  label: `Nozzle ${i}`,
  value: i,
}));

export function repeat(times: number): Array<number> {
  return Array.from({ length: times }, (_, i) => i + 1);
}

export function repeat0(times: number): Array<number> {
  return Array.from({ length: times }, (_, i) => i);
}
