import { Image } from "antd";
import { useWebP } from "@/lib/api";

export function ImageEntryComp(props: { id?: string | null; className?: string }) {
  const { src } = useWebP(props.id ?? undefined);
  if (!props.id) {
    return null;
  }

  return <Image key={props.id} src={src} alt="Image" className={props.className} />;
}
