import { Image, type ImageProps } from "antd";
import { useWebP } from "@/lib/api";

export function ImageEntryComp(props: { entryId?: string | null } & ImageProps) {
  const { entryId, ...rest } = props;
  const { src } = useWebP(entryId ?? undefined);
  if (!entryId) {
    return null;
  }

  return <Image key={entryId} src={src} alt="Image Entry" {...rest} />;
}
