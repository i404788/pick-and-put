"use client";
import type { Subscription } from "@qubit-rs/client";
import { useEffect, useState } from "react";
import type { PnpError } from "@/bindings";

interface UseApiReturn<P> {
  loading: boolean;
  data: P | undefined;
  error: PnpError | null;
}

export function useApiSub<P, A extends unknown[]>(
  use: Subscription<A, P>,
  ...args: A
): UseApiReturn<P> {
  const [data, setData] = useState<P>();
  const [loading, setLoading] = useState<boolean>(true);
  const [error, setError] = useState<PnpError | null>(null);

  useEffect(() => reload(), args);

  function reload(): undefined | (() => void) {
    return use.subscribe(...args, {
      on_data: (data: P) => {
        console.log("Got data", data);
        setData(data);
        setLoading(false);
      },
      on_error: (err) => setError(err as any),
      on_end: () => setError("Subscription ended" as any),
    });
  }

  return { data, loading, error };
}
