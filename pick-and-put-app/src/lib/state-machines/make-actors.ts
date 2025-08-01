import { fromPromise, type PromiseActorLogic } from "xstate";

type MakeActors<T> = {
  [K in keyof T]: T[K] extends (...args: infer A) => Promise<infer R>
    ? PromiseActorLogic<R, A>
    : never;
};

export function makeActors<const T extends Record<string, (...args: any[]) => Promise<any>>>(
  initial: T,
) {
  return Object.fromEntries(
    Object.entries(initial).map(([key, fn]) => [
      key,
      fromPromise(async ({ input }) => fn(...input)),
    ]),
  ) as MakeActors<T>;
}
