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

export function useApi<P>(call: () => Promise<{ Ok : P } | { Err : PnpError }>): { data: P | undefined; readonly loading: boolean; readonly error: PnpError | null } {
  const [data, setResp] = useState<P>();
  const [loading, setLoading] = useState<boolean>(true);
  const [error, setError] = useState<PnpError | null>(null);

  useEffect(() => {
    setError(null);
    setLoading(true);
    
    call()
      .then(unwrap)
      .then((result) => {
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
  }, [call]);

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

