import { CapturedImage, Message, WebpFile } from '@/pnp-lib/pick_and_put_lib';

export function getCapturedImageUrl<T extends CapturedImage | WebpFile | Message>(captured: T): string {
  let png: WebpFile
  if (captured instanceof Message) {
    png = captured.intoCapturedImage().png
  } else if (captured instanceof CapturedImage) {
    png = captured.png
  } else if (captured instanceof WebpFile) {
    png = captured
  } else {
    throw new Error(`Invalid type given: ${captured}`);
  }

  const blob = new Blob([png.bytes], { type: 'image/webp' })
  return URL.createObjectURL(blob)
}