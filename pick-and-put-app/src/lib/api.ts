import { build_client, http } from '@qubit-rs/client';
import { useEffect, useState } from 'react';
import type { QubitServer as Api, ImageRef, PnpError } from '@/bindings';

export type { QubitServer as Api } from '@/bindings';

const API_URL = 'http://192.168.3.168:9944/rpc'; // Update this URL as needed


export function create_api(): Api {
  return build_client<Api>(http(API_URL));
}

export function unwrap<P>(req: { Ok : P } | { Err : PnpError }): P {
  if ('Ok' in req) {
    return req.Ok;
  } else {
    throw req.Err;
  }
}


type ApiFn<P, A extends unknown[]> = (...args: A) => Promise<{ Ok : P } | { Err : PnpError }>;
type ApiAny<P, A extends unknown[]> = { query: ApiFn<P, A> } | { mutate: ApiFn<P, A> } | ApiFn<P, A>;

interface UseApiReturn<P> {
  data: P | null;
  loading: boolean;
  error: PnpError | null;
}

export function useApi<P, A extends unknown[]>(use: ApiAny<P, A>, ...args: A): UseApiReturn<P> {
  const [data, setResp] = useState<P>();
  const [loading, setLoading] = useState<boolean>(true);
  const [error, setError] = useState<PnpError | null>(null);

  useEffect(() => {
    setError(null);
    setLoading(true);

    let callFn: ApiFn<P, A>;
    if ('query' in use) {
      callFn = use.query;
    } else if ('mutate' in use) {
      callFn = use.mutate;
    } else {
      callFn = use;
    }

    callFn(...args)
      .then(unwrap)
      .then((result) => {
        console.log('API response:', result);
        setResp(result);
        setError(null);
      })
      .catch((err) => {
        setError(err);
        setResp(undefined);
      })
      .finally(() => {
        setLoading(false);
      });
  }, args);

  return { data, loading, error };
}

export async function getWebP(api: Api, image: ImageRef): Promise<string> {
  const resp = unwrap(await api.image_get_webp.query(image));
  const bytes = Uint8Array.from(resp.data); // Ensure the data is in the correct format
  const blob = new Blob([bytes], { type: 'image/webp' });
  return URL.createObjectURL(blob);
}

export function useWebP(api: Api, image: ImageRef | undefined): string | undefined {
  const [url, setUrl] = useState<string>();
  useEffect(() => {
    if (image) {
      getWebP(api, image).then(setUrl);
    } else {
      setUrl(undefined);
    }
  }, [api, image])

  return url;
}

// export async function useSub(api: Api, )

