export const NOZZLE_AMOUNT = 8;
export const NOZZLE_OPTIONS = Array.from({ length: NOZZLE_AMOUNT }, (_, i) => ({
  label: `Nozzle ${i + 1}`,
  value: i + 1,
}));

export function repeat(times: number): Array<number> {
  return Array.from({ length: times }, (_, i) => i + 1);
}
