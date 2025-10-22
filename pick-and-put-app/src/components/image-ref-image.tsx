import { Image, type ImageProps } from "antd";
import { useWebP } from "@/lib/api";
import { CameraSide } from "@/bindings";
import { fromPxToMm } from "@/lib/from-px-to-mm";

export function ImageEntryComp(props: { entryId?: string | null } & ImageProps) {
  const { entryId, ...rest } = props;
  const { src } = useWebP(entryId ?? undefined);
  if (!entryId) {
    return null;
  }

  return <Image key={entryId} src={src} alt="Image Entry" {...rest} />;
}

export function ImageEntryCrossed(props: {
  className?: string
  entryId?: string | null
  onClick?: (x: number, y: number, e: MouseEvent) => void;
  side?: CameraSide;
}) {
  const { src } = useWebP(props.entryId ?? undefined);
  if (!src) {
    return null;
  }

  return <div className={"relative w-full h-full " + (props.className ?? '')}>
    {/** biome-ignore lint/performance/noImgElement: We need the onClick event. */}
    {/** biome-ignore lint/a11y/useKeyWithClickEvents: No need for a11y */}
    <img
      src={src.toString()}
      alt="The captured nozzle"
      style={{ objectFit: "contain" }}
      className="w-full h-full"
      onClick={(e) => {
        if (props.onClick) {
          const target = e.currentTarget as HTMLImageElement;
          const rect = target.getBoundingClientRect();
          const x = fromPxToMm(e.clientX - rect.left - target.width / 2, props.side ?? "Left");
          const y = -fromPxToMm(e.clientY - rect.top - target.height / 2, props.side ?? "Left");

          props.onClick(x, y, e as any);
        }
      }}
    />

    <div className="bg-[var(--primary)] h-0.5 w-full absolute top-1/2 left-0 pointer-events-none"></div>
    <div className="bg-[var(--primary)] w-0.5 h-full absolute left-1/2 top-0 pointer-events-none"></div>
  </div>

}