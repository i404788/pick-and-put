import { build_client, http } from '@qubit-rs/client';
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

export async function getWebP(api: Api, image: ImageRef): Promise<string> {
  const resp = unwrap(await api.image_get_webp.query(image));
  const bytes = Uint8Array.from(resp.data); // Ensure the data is in the correct format
  const blob = new Blob([bytes], { type: 'image/webp' });
  return URL.createObjectURL(blob);
}

// export async function useSub(api: Api, )

