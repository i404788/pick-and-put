import { build_client, ws } from "@qubit-rs/client";
import { useContext, useEffect, useMemo, useState } from "react";
import type { QubitServer as Api, ImageRef, PnpError } from "@/bindings";
import { ApiContext } from "@/components/layouts/context-provider";

export type { QubitServer as Api } from "@/bindings";

export const API_URL = "192.168.3.168:9944"; // Update this URL as needed

export function create_api(): Api {
  return build_client<Api>(ws(`ws://${API_URL}/rpc`));
}

export function unwrap<P>(req: { Ok: P } | { Err: PnpError }): P {
  if ("Ok" in req) {
    return req.Ok;
  } else {
    throw req.Err;
  }
}

type ApiFn<P, A extends unknown[]> = (...args: A) => Promise<{ Ok: P } | { Err: PnpError } | P>;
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

export function useApiContext(): Api {
  return useContext(ApiContext);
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
      const result = await callFn(...args);
      if (typeof result !== "object" || result === null) {
        setResp(result);
      } else if ("Ok" in result) {
        setResp(result.Ok);
      } else if ("Err" in result) {
        throw result.Err;
      } else {
        setResp(result);
      }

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

export async function getWebP(api: Api, image: ImageRef): Promise<Blob> {
  const resp = unwrap(await api.image_get_webp.query(image));
  const bytes = Uint8Array.from(resp.data); // Ensure the data is in the correct format
  return new Blob([bytes], { type: "image/webp" });
}

export function useWebP(api: Api, image: ImageRef | undefined): { src?: string; blob?: Blob } {
  const [blob, setBlob] = useState<Blob>();
  const src = useMemo(() => (blob ? URL.createObjectURL(blob) : undefined), [blob]);

  useEffect(() => {
    if (image) {
      setBlob(undefined);
      getWebP(api, image).then(setBlob);
    } else {
      setBlob(undefined);
    }
  }, [api, image]);

  return { src, blob };
}

interface UseFnReturn<A extends unknown[], R> {
  result: R | undefined;
  running: boolean;
  run(...args: A): Promise<R>;
}

export function useFn<R, A extends unknown[]>(fn: (...args: A) => Promise<R>): UseFnReturn<A, R> {
  const [loading, setLoading] = useState<boolean>(false);
  const [result, setResult] = useState<R | undefined>(undefined);

  async function run(...args: A): Promise<R> {
    try {
      setLoading(true);
      const res = await fn(...args);
      setResult(res);
      return res;
    } finally {
      setLoading(false);
    }
  }

  return { running: loading, result, run };
}

// export async function useSub(api: Api, )
