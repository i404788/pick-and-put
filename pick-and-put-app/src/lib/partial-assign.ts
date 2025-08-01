export function assignPartial<T extends object, F extends object>(target: T, source: F): T {
  const out = { ...target };
  for (const key in source) {
    if (source[key] === undefined) continue;

    // @ts-expect-error: TypeScript doesn't narrow the type of `key` to be a key of `T`
    out[key] = source[key] as T[Extract<keyof F, keyof T>];
  }

  return Object.assign(target, out);
}
