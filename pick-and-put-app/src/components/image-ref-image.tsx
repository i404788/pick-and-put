import { Image } from "antd";
import type { ImageRef } from "@/bindings";
import { useWebP } from "@/lib/api";

export function ImageRefImage(props: { ref?: ImageRef; className?: string }) {
  const { src } = useWebP(props.ref);
  if (!props.ref) {
    return null;
  }

  return <Image key={props.ref.id} src={src} alt="Image" className={props.className} />;
}
