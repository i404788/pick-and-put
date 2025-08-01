import { CameraFilled } from "@ant-design/icons";
import { Button, Card, Result } from "antd";
import { CrossedImage } from "@/app/feeder-params/[paramId]/configure/page";
import type { CaptureArgs } from "@/bindings";
import { CaptureArgsController } from "./capture-args";

export function CameraSidebar(props: {
  src?: string;
  args?: CaptureArgs;
  onArgs?: (args: CaptureArgs) => void;
  loading?: boolean;
  error?: boolean | string;
  retry?: () => void;
  retryDisabled?: boolean;
  actions?: React.ReactNode;
  onXY?: (x: number, y: number, e: MouseEvent) => void;
  className?: string;
}) {
  return (
    <Card
      className={props.className}
      style={{ overflow: "hidden" }}
      cover={
        props.error ? (
          <Result
            status="error"
            title="Camera error"
            subTitle={
              typeof props.error === "string"
                ? props.error
                : "An error occurred while capturing the image."
            }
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
