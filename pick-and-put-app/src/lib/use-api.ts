"use client";
import { useEffect, useState } from "react";
import type { PnpError } from "@/bindings";
import { unwrap } from "./api";

type ApiReturn<P> = Promise<{ Ok: P } | { Err: PnpError } | P>;
type ApiFn<P, A extends unknown[]> = (...args: A) => ApiReturn<P>;
type ApiAny<P, A extends unknown[]> =
  | { query: ApiFn<P, A> }
  | { mutate: ApiFn<P, A> }
  | ApiFn<P, A>;

interface UseApiReturn<P> {
  data: P | undefined;
  loading: boolean;
  error: PnpError | null;
  reload: () => Promise<void>;
}

export function useApi<P, A extends unknown[]>(use: ApiAny<P, A>, ...args: A): UseApiReturn<P> {
  const [data, setResp] = useState<P>();
  const [loading, setLoading] = useState<boolean>(true);
  const [error, setError] = useState<PnpError | null>(null);

  useEffect(() => void reload(), args);

  async function reload() {
    setError(null);
    setLoading(true);

    let callFn: ApiFn<P, A>;
    if ("query" in use) {
      callFn = use.query;
    } else if ("mutate" in use) {
      callFn = use.mutate;
    } else {
      callFn = use;
    }

    try {
      const result = await callFn(...args).then(unwrap);
      setResp(result);
      setError(null);
    } catch (error) {
      setError(error as any);
      setResp(undefined);
    } finally {
      setLoading(false);
    }
  }

  return { data, loading, error, reload };
}
