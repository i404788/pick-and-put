"use client";
import {
  ArrowUpOutlined,
  DeleteFilled,
  ShrinkOutlined,
  VerticalAlignBottomOutlined,
} from "@ant-design/icons";
import { Alert, Avatar, Button, Card, Descriptions, Popconfirm, Table, Tag } from "antd";
import useModal from "antd/es/modal/useModal";
import type { ActiveProgram, ActiveProgramNext, ActiveProgramStep } from "@/bindings";
import { getWebP, unwrap, useApiContext } from "@/lib/api";
import { quickCrosshair } from "@/lib/quick-crosshair";
import { ActiveProgramLogs } from "./active-program-logs";
import { type ActiveProgramProps, QuickLoading } from "./page";

export function ActiveProgramActive({ $, send }: ActiveProgramProps) {
  const api = $.context.api;
  const active = $.context.active;

  function pointXY(x: number, y: number) {
    api.activeProgram.pcbXYPoint.mutate(x, y).then(unwrap);
  }

  if (!active) {
    return <QuickLoading message="Loading active program..." />;
  }

  return (
    <div className="grid gap-4 max-w-2xl">
      {$.context.error && (
        <Alert message={<pre>{JSON.stringify($.context.error, null, 2)}</pre>} type="error" />
      )}
      <Card>
        <Descriptions
          title="Compile Overview"
          items={[
            { label: "Program", children: active.program.name },
            {
              label: "Next",
              children: <NextStep next={active.next} active={active} />,
            },
            { label: "Request", children: `${active.finished} / ${active.totalRequested}` },
            {
              label: "Board size",
              children: `${active.program.boardSize[0]} x ${active.program.boardSize[1]}`,
            },
          ]}
        />

        <div className="flex mt-6 gap-2">
          <Button
            icon={<DeleteFilled />}
            danger
            type="text"
            disabled={!$.can({ type: "remove" })}
            onClick={() => send({ type: "remove" })}
          >
            Remove
          </Button>
          <div className="flex-1"></div>
          {$.can({ type: "step.realignCurrent" }) && (
            <Button
              color="yellow"
              variant="dashed"
              onClick={() => send({ type: "step.realignCurrent" })}
            >
              Realign current
            </Button>
          )}
          {$.can({ type: "step.to" }) && (
            <Button
              color="red"
              variant="dashed"
              onClick={() =>
                send({ type: "step.to", to: { type: "ConveyerMove" } as ActiveProgramNext })
              }
            >
              Step PCB
            </Button>
          )}

          {$.context.active?.next.type === "Initialize" ? (
            <Popconfirm
              title="Please make sure no PCB is on the Conveyor belt"
              onConfirm={() => send({ type: "step.once" })}
              okText="Yes, I am sure"
            >
              <Button variant="solid" color="purple" disabled={!$.can({ type: "step.once" })}>
                Initialize
              </Button>
            </Popconfirm>
          ) : (
            <Button
              disabled={!$.can({ type: "step.once" })}
              onClick={() => send({ type: "step.once" })}
            >
              Step once
            </Button>
          )}
        </div>
      </Card>

      <ActiveProgramSteps steps={active.steps} />

      <ActiveProgramLogs />
    </div>
  );
}

export function ActiveProgramSteps({ steps }: { steps: ActiveProgramStep[] }) {
  return (
    <Table
      size="small"
      dataSource={steps}
      rowKey={(steo) => steps.indexOf(steo).toString()}
      columns={[
        {
          title: "Step",
          dataIndex: "",
          render: (_, step: ActiveProgramStep) => <ActiveProgramStepLine step={step} />,
        },
      ]}
      footer={(c) => (
        <div className="flex gap-2">
          <span className="text-gray-500">Total steps: {steps.length}</span>
        </div>
      )}
    />
  );
}

function NextStep({ next, active }: { next: ActiveProgramNext; active: ActiveProgram }) {
  if (next.type === "Step") {
    return (
      <Tag color="green">
        Step {next.step} / {active.steps.length}
      </Tag>
    );
  } else if (next.type === "RetryStep") {
    return (
      <Tag color="warning">
        Retry step {next.step} / {active.steps.length}
      </Tag>
    );
  } else if (next.type === "ConveyerMove") {
    return <Tag color="green">Conveyer move</Tag>;
  } else if (next.type === "DetectMatrix") {
    return <Tag color="green">Detect matrix</Tag>;
  } else if (next.type === "Initialize") {
    return <Tag color="cyan">Initialize</Tag>;
  }

  <Tag color="default">{JSON.stringify(next, null, 2)}</Tag>;
}
function ActiveProgramStepLine({ step }: { step: ActiveProgramStep }) {
  const api = useApiContext();

  const [modal, Context] = useModal();
  function pointXY(x: number, y: number) {
    api.activeProgram.pcbXYPoint.mutate(x, y).then(unwrap);
  }
  async function captureXY(x: number, y: number) {
    const image = await api.activeProgram.pcbXYCapture.mutate(x, y).then(unwrap);
    const webp = await getWebP(api, image.id);
    const url = URL.createObjectURL(webp);
    const crosshair = await quickCrosshair(url);

    modal.info({
      content: <img src={crosshair} alt="Crosshair" style={{ maxWidth: "100%" }} />,
      title: "Crosshair",
      width: 600,
    });
  }

  if (step.type === "PickUp") {
    if (step.from === "Feeder") {
      return (
        <div className="flex gap-2 items-center">
          <Avatar className="bg-blue-300!" size="small" icon={<ArrowUpOutlined />} />
          Nozzle {step.nozzleId} from Feeder {step.feeder_id}
        </div>
      );
    } else if (step.from === "Place") {
      return (
        <div className="flex gap-2 items-center">
          <Avatar className="bg-blue-300!" size="small" icon={<ArrowUpOutlined />} />
          Nozzle {step.nozzleId} from {step.x} {step.y} {step.z}
        </div>
      );
    } else if (step.from === "Tray") {
      return (
        <div className="flex gap-2 items-center">
          <Avatar className="bg-blue-300!" size="small" icon={<ArrowUpOutlined />} />
          Nozzle {step.nozzleId} tray at {step.startX} {step.startY}
        </div>
      );
    }
  }

  if (step.type === "ScanNozzle") {
    return (
      <div className="flex gap-2 items-center">
        <Avatar className="bg-amber-300!" size="small" icon={<ShrinkOutlined />} />
        Allign nozzle {step.nozzle_id}
      </div>
    );
  }

  if (step.type === "PlaceDown") {
    return (
      <div className="flex gap-2 items-center">
        {Context}
        <Avatar className="bg-red-300!" size="small" icon={<VerticalAlignBottomOutlined />} />
        Place nozzle {step.nozzle_id}: {step.pcb_x};{step.pcb_y} {step.rotation}°
        <div className="flex-1"></div>
        <Button onClick={() => pointXY(step.pcb_x, step.pcb_y)} type="link" size="small">
          Point out
        </Button>
        <Button onClick={() => captureXY(step.pcb_x, step.pcb_y)} type="link" size="small">
          Capture
        </Button>
      </div>
    );
  }

  return JSON.stringify(step, null, 2);
}
