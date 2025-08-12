import { CameraFilled } from "@ant-design/icons";
import { Button, Card, Result } from "antd";
import { CrossedImage } from "@/app/components/[compid]/pickup-params/page";
import type { CaptureArgs, PnpError } from "@/bindings";
import { CaptureArgsController } from "./capture-args";

export function CameraSidebar(props: {
  src?: string;
  args?: CaptureArgs;
  onArgs?: (args: CaptureArgs) => void;
  loading?: boolean;
  error?: boolean | PnpError | string;
  retry?: () => void;
  retryDisabled?: boolean;
  actions?: React.ReactNode;
  onXY?: (x: number, y: number, e: MouseEvent) => void;
  className?: string;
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
                <Button type="primary" key="retry" onClick={() => props.retry?.()}>
                  Retry
                </Button>
              ),
            ]}
          />
        ) : (
          <CrossedImage
            src={props.src}
            loading={props.loading}
            onClick={(x, y) => props.onXY?.(x, y, new MouseEvent("click"))}
          />
        )
      }
    >
      {props.args && (
        <CaptureArgsController args={props.args} onChange={(args) => props.onArgs?.(args)} />
      )}

      <div className="mt-4 flex gap-2">
        {props.retry && (
          <Button
            onClick={() => props.retry?.()}
            disabled={props.retryDisabled}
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
