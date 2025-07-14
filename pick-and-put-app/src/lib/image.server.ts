"use server"

import { randomUUID } from 'node:crypto';
import fs from 'node:fs/promises';
import 'server-only';

export async function saveImage(image: Uint8Array<ArrayBufferLike>, type: 'components' | 'nozzles' | 'temp', id?: string): Promise<{ path: string; id: string }> {
  id ??= randomUUID()

  const dir = `public/images/${type}`;
  await fs.mkdir(dir, { recursive: true });

  const path = `${dir}/${id}.png`;
  const buffer = Buffer.from(image);
  await fs.writeFile(path, buffer);

  return { id, path }
}