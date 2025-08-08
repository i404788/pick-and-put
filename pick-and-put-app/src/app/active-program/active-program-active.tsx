"use client";
import {
  ArrowUpOutlined,
  DeleteFilled,
  ShrinkOutlined,
  VerticalAlignBottomOutlined,
} from "@ant-design/icons";
import { Avatar, Button, Card, Descriptions, Table, Tag } from "antd";
import type { ActiveProgram, ActiveProgramNext, ActiveProgramStep } from "@/bindings";
import { type ActiveProgramProps, QuickLoading } from "./page";

export function ActiveProgramActive({ $, send }: ActiveProgramProps) {
  const api = $.context.api;
  const active = $.context.active;

  if (!active) {
    return <QuickLoading message="Loading active program..." />;
  }

  return (
    <div className="grid gap-4 max-w-2xl">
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
              color="purple"
              variant="dashed"
              onClick={() => send({ type: "step.realignCurrent" })}
            >
              Realign current
            </Button>
          )}
          <Button
            disabled={!$.can({ type: "step.once" })}
            onClick={() => send({ type: "step.once" })}
          >
            Step once
          </Button>
        </div>
      </Card>

      <ActiveProgramSteps steps={active.steps} />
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

  if (step.type === "PlaceDown" && step.to === "Place") {
    return (
      <div className="flex gap-2 items-center">
        <Avatar className="bg-red-300!" size="small" icon={<VerticalAlignBottomOutlined />} />
        Place nozzle {step.x} {step.y} {step.z}
      </div>
    );
  }

  return JSON.stringify(step, null, 2);
}
