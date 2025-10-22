import { CameraFilled } from "@ant-design/icons";
import { Button, Card, Result } from "antd";
import type { CameraSide, CaptureArgs, ImageEntry, PnpError } from "@/bindings";
import { useWebP } from "@/lib/api";
import { fromPxToMm } from "@/lib/from-px-to-mm";
import { CaptureArgsController } from "./capture-args";

export function CrossedImage(props: {
  src?: string;
  loading?: boolean;
  onClick?: (x: number, y: number, e: MouseEvent) => void;
  side?: CameraSide;
}) {
  if (!props.src) return null;

  return (
    <div className="relative w-full h-full">
      {/** biome-ignore lint/performance/noImgElement: We need the onClick event. */}
      {/** biome-ignore lint/a11y/useKeyWithClickEvents: No need for a11y */}
      <img
        src={props.src}
        alt="The captured nozzle"
        style={{ objectFit: "contain" }}
        className="w-full h-full"
        onClick={(e) => {
          if (props.onClick) {
            const target = e.currentTarget as HTMLImageElement;
            const rect = target.getBoundingClientRect();
            const x = -fromPxToMm(e.clientX - rect.left - target.width / 2, props.side ?? "Left");
            const y = fromPxToMm(e.clientY - rect.top - target.height / 2, props.side ?? "Left");

            props.onClick(x, y, e as any);
          }
        }}
      />

      <div className="bg-[var(--primary)] h-0.5 w-full absolute top-1/2 left-0 pointer-events-none"></div>
      <div className="bg-[var(--primary)] w-0.5 h-full absolute left-1/2 top-0 pointer-events-none"></div>
    </div>
  );
}

export function CameraSidebar(props: {
  src?: URL | string;
  imageEntry?: ImageEntry;
  loading?: boolean;
  error?: boolean | PnpError | string;
  actions?: React.ReactNode;
  onXY?: (x: number, y: number, e: MouseEvent) => void;
  className?: string;

  args?: {
    value: CaptureArgs;
    onChange: (args: CaptureArgs) => void;
  };

  retry?: {
    disabled?: boolean;
    onClick?: () => void;
  };
}) {
  let error: string | undefined;
  if (props.error) {
    if (typeof props.error === "string") {
      error = props.error;
    } else if (typeof props.error === "boolean") {
      error = "An error occurred while capturing the image.";
    } else if ("message" in props.error && typeof props.error.message === "string") {
      error = `${props.error.kind}: ${props.error.message}`;
    } else {
      error = `Error kind: ${props.error.kind}`;
    }
  }

  const { src } = useWebP(props.imageEntry);

  return (
    <Card
      className={props.className}
      style={{ overflow: "hidden" }}
      cover={
        error ? (
          <Result
            status="error"
            title="Camera error"
            subTitle={error}
            extra={[
              props.retry && (
                <Button
                  type="primary"
                  key="retry"
                  disabled={props.retry.disabled}
                  onClick={() => props.retry?.onClick?.()}
                >
                  Retry
                </Button>
              ),
            ]}
          />
        ) : (
          <CrossedImage
            src={src ?? props.src}
            loading={props.loading}
            onClick={(x, y) => props.onXY?.(x, y, new MouseEvent("click"))}
          />
        )
      }
    >
      {props.args && (
        <CaptureArgsController
          args={props.args.value}
          onChange={(args) => props.args?.onChange(args)}
        />
      )}

      <div className="mt-4 flex gap-2">
        {props.retry && (
          <Button
            onClick={() => props.retry?.onClick?.()}
            disabled={props.retry.disabled}
            loading={props.loading}
            icon={<CameraFilled />}
            className="px-6!"
          />
        )}

        {props.actions}
      </div>
    </Card>
  );
}
