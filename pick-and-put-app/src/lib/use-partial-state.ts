import { useState } from "react";
import { mergeDeep } from "remeda";

type PartialDeep<T> = {
  [P in keyof T]?: T[P] extends object ? PartialDeep<T[P]> : T[P];
};

export interface UsePartialStateReturn<T> {
  value: T;
  update(value: PartialDeep<T>): void;
  set(value: T): void;
}

export function usePartialState<T>(): UsePartialStateReturn<T | undefined>;
export function usePartialState<T>(initial: T): UsePartialStateReturn<T>;
export function usePartialState<T>(initial?: T): UsePartialStateReturn<T> {
  const [value, $value] = initial ? useState<T>(initial) : useState<T>();

  function update(value: Partial<T>) {
    if (!value) {
      $value(value as any);
    }
    const newValue = mergeDeep(value, value);
    return value;
  }

  return {
    value,
    set: $value,
    update(v: Partial<T>) {
      const newValue: T = mergeDeep(value! ?? {}, v);
      $value(newValue);
    },
  };
}
