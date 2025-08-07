export type LooseEnumType = string | { [key: string]: any };

export function matches<
  V extends LooseEnumType,
  M extends V extends string ? V : V extends object ? keyof V : never,
>(value: null | undefined | V, matcher: M): boolean {
  if (!value) return false;

  if (typeof value === "object") {
    return matcher in value;
  }

  return value === matcher;
}
