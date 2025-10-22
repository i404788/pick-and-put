"use client";
import { build_client, ws } from "@qubit-rs/client";
import { useContext, useEffect, useMemo, useState } from "react";
import type { QubitServer as Api, ImageEntry, PnpError } from "@/bindings";
import { ApiContext } from "@/components/layouts/context-provider";

export type { QubitServer as Api } from "@/bindings";

export const API_URL = process.env.NEXT_PUBLIC_API_URL ?? 'http://192.168.3.168:9944';

export function create_api(): Api {
  const url = new URL(API_URL)
  url.protocol = 'ws:'
  url.pathname = '/rpc'

  return build_client<Api>(ws(url.toString()));
}

export function unwrap<P>(req: { Ok: P } | { Err: PnpError } | P): P {
  if (typeof req !== "object" || req === null) {
    return req as P;
  } else if ("Ok" in req) {
    return req.Ok;
  } else if ("Err" in req) {
    throw req.Err;
  } else {
    return req as P;
  }
}
export function useApiContext(): Api {
  return useContext(ApiContext);
}

export async function getRawWebP(image: ImageEntry | string, api: Api): Promise<Blob> {
  const id = typeof image === "string" ? image : image.id;
  const resp = unwrap(await api.db.images.getWebP.query(id));

  const bytes = Uint8Array.from(resp); // Ensure the data is in the correct format
  return new Blob([bytes], { type: "image/webp" });
}

export async function getWebP(image: ImageEntry | string): Promise<URL> {
  const id = typeof image === "string" ? image : image.id;
  const url = new URL(API_URL)
  url.pathname = `/files/images/${id}.webp`

  return url
}

export function useWebP(image: ImageEntry | undefined | string): { src?: URL } {
  const api = useContext(ApiContext);
  const [src, $src] = useState<URL>();

  useEffect(() => {
    if (image) {
      $src(undefined);
      getWebP(image).then($src);
    } else {
      $src(undefined);
    }
  }, [api, image]);

  return { src };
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

export function isPnpError(error: unknown): error is PnpError {
  return typeof error === "object" && error !== null && "code" in error && "message" in error;
}
