"use client";

import { CameraFilled } from "@ant-design/icons";
import { useMachine } from "@xstate/react";
import { Button, Card, Descriptions, InputNumber, Modal, Result, Select, Spin } from "antd";
import { useParams, useRouter } from "next/navigation";
import { CaptureArgsController } from "@/components/capture-args";
import { useApiContext, useWebP } from "@/lib/api";
import StateMachine from "./configure.sm";

const RATO = 0.0258;
function fromPxToMm(px: number): number {
  return px * RATO;
}

export default function ConfigureParamPage() {
  const id = useParams().paramId as string;
  const api = useApiContext();

  const [$, send] = useMachine(StateMachine, { input: { api, paramId: id } });
  const { src: imgSrc } = useWebP(api, $.context.imageRef);

  const router = useRouter();

  if ($.matches("loading") || $.matches("setup"))
    return (
      <Spin spinning={$.matches("loading")} tip="Loading initial feeder position...">
        <Card title="Choose Feeder" className="w-[400px]">
          <p>Select a feeder & nozzle to configure its parameters.</p>

          <Select
            className="mt-4! w-full"
            loading={$.matches("loading")}
            onChange={(value) => send({ type: "set", feederId: value })}
            placeholder="Select a feeder"
            options={[...Array(64).keys()].map((i) => ({
              label: `Feeder ${i + 1}`,
              value: i + 1,
            }))}
          />

          <Select
            className="mt-4! w-full"
            loading={$.matches("loading")}
            onChange={(value) => send({ type: "set", nozzleId: value })}
            placeholder="Select a nozzle"
            options={[...Array(8).keys()].map((i) => ({
              label: `Nozzle ${i + 1}`,
              value: i + 1,
            }))}
          />

          <div className="flex justify-end">
            <Button
              variant="solid"
              color="primary"
              className="mt-4"
              onClick={() => send({ type: "next" })}
              disabled={!$.can({ type: "next" })}
            >
              Initialize
            </Button>
          </div>
        </Card>
      </Spin>
    );

  return (
    <div className="grid grid-cols-[auto_1fr] gap-4">
      <Modal
        open={$.matches("saved")}
        title="Parameters saved!"
        okText="Return"
        onOk={() => router.push(`/feeder-params/${id}`)}
        closable={false}
        cancelText="Restart"
        onCancel={() => location.reload()}
      >
        You can now return
      </Modal>

      <div className="w-[364px] aspect-square gap-2 flex flex-col">
        <Card
          loading={$.matches({ offsetXY: "capturingFeeder" })}
          cover={
            $.matches({ offsetXY: "capturingFailed" }) ? (
              <Result
                status="error"
                title="Failed to capture image"
                subTitle="This can happen many times, please retry."
                extra={[
                  <Button type="primary" key="retry" onClick={() => send({ type: "retry" })}>
                    Retry
                  </Button>,
                ]}
              />
            ) : (
              <CrossedImage
                src={imgSrc}
                loading={$.matches({ offsetXY: "capturingFeeder" })}
                onClick={(x, y) => send({ type: "add.offsetXY", offsetX: x, offsetY: y })}
              />
            )
          }
        >
          <CaptureArgsController
            args={$.context.captureArgs}
            onChange={(args) => {
              $.context.captureArgs = args;
            }}
          />
          <div className="mt-4 flex gap-2">
            <Button
              onClick={() => send({ type: "capture" })}
              loading={$.matches({ offsetXY: "capturingFeeder" })}
              disabled={!$.can({ type: "capture" })}
              icon={<CameraFilled />}
              className="px-6!"
            />

            <Button
              onClick={() => send({ type: "save" })}
              disabled={!$.can({ type: "save" })}
              loading={$.matches("saving")}
              type="primary"
              className="flex-1"
            >
              Save
            </Button>
          </div>
        </Card>
      </div>

      <div className="grid gap-4 content-start">
        <div className="flex justify-end"></div>
        <Card>
          <Descriptions
            title="Head position offsets"
            extra={
              <Button
                type="link"
                onClick={() => send({ type: "set.offsetXY", offsetX: 0, offsetY: 0 })}
              >
                Reset
              </Button>
            }
            column={2}
            items={[
              { label: "Offset X", children: $.context.params?.offsetX ?? 0 },
              { label: "Offset Y", children: $.context.params?.offsetY ?? 0 },
              { label: "current X", children: $.context.initial?.x ?? 0 },
              { label: "current Y", children: $.context.initial?.y ?? 0 },
            ]}
          />

          <div className="mt-4">
            {$.matches("offsetXY") && (
              <Button type="primary" onClick={() => send({ type: "next" })}>
                Next offset Z
              </Button>
            )}
          </div>
        </Card>
        <Card>
          <Descriptions
            title="Nozzle heights offsets"
            items={[
              {
                label: "Z",
                children: (
                  <InputNumber
                    size="small"
                    min={-600}
                    max={2000}
                    step={20}
                    value={$.context.params?.offsetZ ?? 0}
                    onChange={(val) => send({ type: "set.offsetZ", offsetZ: val ?? 0 })}
                    disabled={!$.can({ type: "set.offsetZ" })}
                  />
                ),
              },
            ]}
          />

          {$.matches("offsetZ") && (
            <div className="flex mt-4 gap-2">
              <Button
                onClick={() => send({ type: "feeder.toggle" })}
                variant={$.matches({ offsetZ: { feeder: "open" } }) ? "dashed" : "solid"}
                color={$.matches({ offsetZ: { feeder: "open" } }) ? "danger" : "primary"}
                disabled={!$.can({ type: "feeder.toggle" })}
              >
                {$.matches({ offsetZ: { feeder: "open" } }) ? "Feeder close" : "Feeder open"}
              </Button>

              <Button
                onClick={() => send({ type: "sucking.toggle" })}
                variant={$.matches({ offsetZ: { sucking: "suck" } }) ? "dashed" : "solid"}
                color={$.matches({ offsetZ: { sucking: "suck" } }) ? "danger" : "primary"}
                disabled={!$.can({ type: "sucking.toggle" })}
              >
                {$.matches({ offsetZ: { sucking: "suck" } }) ? "Stop sucking" : "Start sucking"}
              </Button>

              <Button
                onClick={() => send({ type: "nozzle.toggle" })}
                variant={$.matches({ offsetZ: { nozzle: "up" } }) ? "dashed" : "solid"}
                color={$.matches({ offsetZ: { nozzle: "up" } }) ? "danger" : "primary"}
                disabled={!$.can({ type: "nozzle.toggle" })}
              >
                {$.matches({ offsetZ: { nozzle: "up" } }) ? "Nozzle down" : "Nozzle up"}
              </Button>

              <Button
                onClick={() => send({ type: "capture" })}
                variant="solid"
                disabled={!$.can({ type: "capture" })}
              >
                Capture component
              </Button>

              <Button
                onClick={() => send({ type: "waste" })}
                variant="solid"
                color="danger"
                disabled={!$.can({ type: "waste" })}
              >
                Waste component
              </Button>
            </div>
          )}
        </Card>
      </div>
    </div>
  );
}

export function CrossedImage(props: {
  src?: string;
  loading?: boolean;
  onClick?: (x: number, y: number, e: MouseEvent) => void;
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
            const x = -fromPxToMm(e.clientX - rect.left - target.width / 2);
            const y = fromPxToMm(e.clientY - rect.top - target.height / 2);

            const roundX = Math.round(x * 100) / 100;
            const roundY = Math.round(y * 100) / 100;
            console.log("Click at", x, y, "rounded to", roundX, roundY);

            props.onClick(roundX, roundY, e);
          }
        }}
      />

      <div className="bg-[var(--primary)] h-0.5 w-full absolute top-1/2 left-0 pointer-events-none"></div>
      <div className="bg-[var(--primary)] w-0.5 h-full absolute left-1/2 top-0 pointer-events-none"></div>
    </div>
  );
}
