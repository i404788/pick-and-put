import { useState } from "react";

export function debounce<T extends () => any>(fn: T, delay: number = 300): T {
  let timeout: number;

  return (...args: any[]): any => {
    clearTimeout(timeout);

    timeout = window.setTimeout(() => {
      fn(...args);
    }, delay);
  }
}

export function debounce_since<V, T extends () => V>(fn: T, last_execution: number, delay: number = 300): V | undefined {
  if (last_execution < +Date.now() - delay) {
    return fn()
  }
}

export function useDebounce<V, T extends () => V>(fn: T, delay: number): T {
  const [last_exec, $last_exec] = useState<number>(0);
  const [last_value, $last_value] = useState<V | null>(null);

  return () => {
    debounce_since(() => {
      $last_exec(+Date.now())
      $last_value(fn());
    }, last_exec, delay);

    return last_value;
  }
}
