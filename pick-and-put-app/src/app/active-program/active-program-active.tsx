"use client";
import {
  ArrowUpOutlined,
  DeleteFilled,
  EnterOutlined,
  ShrinkOutlined,
  VerticalAlignBottomOutlined,
} from "@ant-design/icons";
import {
  Alert,
  Avatar,
  Button,
  Card,
  Descriptions,
  Dropdown,
  Image,
  InputNumber,
  Table,
  Tag,
} from "antd";
import useModal from "antd/es/modal/useModal";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useEffect, useState } from "react";
import type {
  ActiveProgram,
  ActiveProgramNext,
  ActiveProgramStep,
  RunContinuesState,
} from "@/bindings";
import { OverlayPcb } from "@/components/overlay-pcb";
import { getRawWebP, getWebP, unwrap, useApiContext } from "@/lib/api";
import { assert } from "@/lib/assert";
import { quickCrosshair } from "@/lib/quick-crosshair";
import { ActiveProgramLogs } from "./active-program-logs";
import { type ActiveProgramProps, QuickLoading } from "./oldpage";

export function ActiveProgramActive({ $, send }: ActiveProgramProps) {
  const { api, active, continues } = $.context;
  const [modal, Context] = useModal();

  const [speed, $speed] = useState(active?.speedPrec ?? 1);

  useEffect(() => {
    const next = active?.next;
    if (!next) return;

    if (next.type === "ConfirmPlacedComponent") {
      confirmPlaced(next);
    }
    if (next.type === "Initialize") {
      api.conveyor.action.mutate("Lower").then(unwrap);
      api.conveyor.action.mutate("Unblock").then(unwrap);
    }

    $speed(active.speedPrec);
  }, [active?.next]);

  // TODO: Tray?
  async function confirmPlaced(next: ActiveProgramNext & { type: "ConfirmPlacedComponent" }) {
    const previous = active?.steps[next.placedown_step];
    assert(
      previous && previous.type === "PlaceDown",
      `Expected previous step to be PlaceDown, got ${previous?.type}`,
    );

    const image = await api.activeProgram.pcbXYCapture
      .mutate(previous.pcb_x, previous.pcb_y, previous.nozzle_id)
      .then(unwrap);

    await api.head.moveToWait.mutate({ align: "Center", x: 300, y: 300 }).then(unwrap);

    const webp = await getRawWebP(image.id, api);
    const crosshaired = await quickCrosshair(webp);

    async function continueRunning() {
      if (next.run_continues !== "none") {
        await api.activeProgram.runContinuesSet.mutate(next.run_continues).then(unwrap);
      } else {
        await api.activeProgram.stepOnce.mutate().then(unwrap);
      }
    }

    async function confirmPlacement() {
      const resp = await api.db.compDefs.get.query(next.comp_def_id).then(unwrap);

      resp.feederParams ??= {};
      resp.feederParams.confirmed = true;

      await api.db.compDefs.set.mutate(next.comp_def_id, resp).then(unwrap);
    }

    const ref = modal.confirm({
      width: 600,
      title: "Please confirm first placement",
      closable: false,
      footer: null,

      content: (
        <div className="grid gap-2">
          <Image
            src={crosshaired}
            alt="Crosshair"
            style={{ maxWidth: "100%" }}
          />
          <div className="my-2">Has the component been placed correctly?</div>
          <div className="flex gap-2">
            <Link
              href={`/components/${next.comp_def_id}`}
              target="_blank"
            >
              <Button type="link">Component def</Button>
            </Link>

            <div className="flex-1"></div>

            <Button
              variant="filled"
              color="red"
              onClick={async () => {
                await continueRunning();
                ref.destroy();
              }}
            >
              Ignore
            </Button>
            <Button
              variant="filled"
              color="green"
              onClick={async () => {
                await confirmPlacement();
                await continueRunning();
                ref.destroy();
              }}
            >
              Confirm
            </Button>
          </div>
        </div>
      ),
    });
  }

  async function submitSpeed() {
    await api.activeProgram.setSpeed.mutate(speed).then(unwrap);
  }

  if (!active) {
    return <QuickLoading message="Loading active program..." />;
  }

  return (
    <div className="grid gap-4 max-w-6xl">
      {Context}
      {$.context.error && (
        <Alert
          message={<pre>{JSON.stringify($.context.error, null, 2)}</pre>}
          type="error"
        />
      )}
      <Card>
        <Descriptions
          title="Compile Overview"
          items={[
            { label: "Program", children: active.program.name },
            {
              label: "Next",
              children: (
                <NextStep
                  next={active.next}
                  active={active}
                />
              ),
            },
            { label: "Request", children: `${active.finished} / ${active.totalRequested}` },
            {
              label: "Board size",
              children: `${active.program.boardSize[0]} x ${active.program.boardSize[1]}`,
            },
            {
              label: "Continuous",
              children: $.context.continues ? <Continues until={$.context.continues} /> : null,
            },
            {
              label: "Speed",
              children: (
                <InputNumber
                  value={speed * 100}
                  onChange={(p) => $speed((p ?? 100) / 100)}
                  onPressEnter={submitSpeed}
                  onBlur={submitSpeed}
                  suffix={<span>%</span>}
                />
              ),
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

          <Actions
            continues={continues}
            active={active}
            $={$}
            send={send}
          />
        </div>
      </Card>

      <div className="grid grid-cols-2 gap-4">
        <ActiveProgramSteps
          active={active}
          steps={active.steps}
          next={active.next}
        />

        <ActiveProgramLogs active={active} />
      </div>
    </div>
  );
}

export function ActiveProgramSteps({
  steps,
  next,
  active,
}: {
  steps: ActiveProgramStep[];
  next?: ActiveProgramNext;
  active: ActiveProgram;
}) {
  const api = useApiContext();
  function stepTo(index: number) {
    api.activeProgram.stepTo
      .mutate({
        type: "Step",
        step: index,
      })
      .then(unwrap);
  }

  function stepUntil(index: number) {
    api.activeProgram.runContinuesSet.mutate({ step: index }).then(unwrap);
  }

  return (
    <Table
      size="small"
      dataSource={steps}
      rowKey={(steo) => steps.indexOf(steo).toString()}
      pagination={{ pageSize: 50 }}
      columns={[
        {
          title: "#",
          dataIndex: "",
          align: "center",
          onCell: () => ({ style: { padding: 0 } }),
          render: (_, step: ActiveProgramStep) => (
            <Button
              variant="link"
              color="primary"
              size="small"
              onClick={() => stepTo(steps.indexOf(step))}
            >
              {steps.indexOf(step)}
            </Button>
          ),
        },
        {
          title: "Step",
          dataIndex: "",
          render: (_, step: ActiveProgramStep) => (
            <ActiveProgramStepLine
              step={step}
              next={next}
              active={active}
              index={steps.indexOf(step)}
            />
          ),
        },
        {
          title: "",
          dataIndex: "",
          align: "center",
          onCell: () => ({ style: { padding: 0 } }),
          render: (_, step: ActiveProgramStep) => (
            <Button
              variant="link"
              color="primary"
              size="small"
              icon={<EnterOutlined />}
              onClick={() => stepUntil(steps.indexOf(step))}
            />
          ),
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

function Continues({ until }: { until: RunContinuesState }) {
  if (until === "completeAll") {
    return <Tag color="green">Complete all</Tag>;
  } else if (until === "completeOne") {
    return <Tag color="green">Complete one</Tag>;
  } else if (until === "none") {
    return <Tag color="red">None</Tag>;
  } else if ("step" in until) {
    return <Tag color="yellow">Step {until.step}</Tag>;
  }

  return <Tag color="default">{JSON.stringify(until, null, 2)}</Tag>;
}

function Actions({
  continues,
  active,
  send,
  $,
}: { continues: RunContinuesState; active: ActiveProgram } & ActiveProgramProps) {
  const [modal, Context] = useModal();
  const { api } = $.context;
  const actions = [];

  async function initialize(force: boolean = false) {
    const status = await api.conveyor.status.query().then(unwrap);
    // To be sure nothing is on the conveyor, we lower it and unblock it.
    await api.conveyor.action.mutate("Lower").then(unwrap);
    await api.conveyor.action.mutate("Unblock").then(unwrap);

    if (
      !force &&
      (status.scannerBlocker || status.scannerEntrance || status.scannerExit || status.scannerRaise)
    ) {
      modal.confirm({
        title: "Scanner found PCB",
        content: "Please remove the PCB from the track before continuing.",
        cancelText: "Force initialize",
        onCancel: () => initialize(true),
      });

      return;
    }

    if (!status.widthInitialized) {
      modal.confirm({
        title: "Zero conveyor",
        content: "Conveyor is not zeroed yet. Please make sure there is NO PCB on the conveyor.",
        closable: false,

        okText: "Zero conveyor",
        onOk: async () => {
          await api.conveyor.action.mutate("TrackZero").then(unwrap);
          send({ type: "step.once" });
        },
      });
    } else {
      send({ type: "step.once" });
    }
  }

  async function runContinues(until: RunContinuesState) {
    await api.activeProgram.runContinuesSet.mutate(until).then(unwrap);
  }

  if ($.can({ type: "step.realignCurrent" })) {
    actions.push(
      <Button
        color="yellow"
        variant="dashed"
        onClick={() => send({ type: "step.realignCurrent" })}
      >
        Realign current
      </Button>,
    );
  }

  if ($.can({ type: "step.to" })) {
    actions.push(
      <Button
        color="red"
        variant="dashed"
        onClick={() => send({ type: "step.to", to: { type: "ConveyerMove" } as ActiveProgramNext })}
      >
        Step PCB
      </Button>,
    );
  }

  if ($.can({ type: "step.realignCurrent" })) {
    actions.push(
      <Button
        color="yellow"
        variant="dashed"
        onClick={() => send({ type: "step.realignCurrent" })}
      >
        Realign current
      </Button>,
    );
  }

  if (active.next.type === "Initialize") {
    actions.push(
      <Button
        variant="solid"
        color="purple"
        disabled={!$.can({ type: "step.once" })}
        onClick={() => initialize()}
      >
        Initialize
      </Button>,
    );
  } else if (continues && continues !== "none") {
    actions.push(
      <Button
        variant="solid"
        color="red"
        onClick={() => runContinues("none")}
      >
        Stop continuous
      </Button>,
    );
  } else {
    actions.push(
      <Dropdown.Button
        menu={{
          items: [{ key: "until.done", label: "Run continues" }],
          onClick: () => runContinues("completeAll"),
        }}
        disabled={!$.can({ type: "step.once" })}
        onClick={() => send({ type: "step.once" })}
      >
        Step once
      </Dropdown.Button>,
    );
  }

  return (
    <>
      {Context}
      {actions}
    </>
  );
}

function NextStep({ next, active }: { next: ActiveProgramNext; active: ActiveProgram }) {
  if (next.type === "Step") {
    return (
      <Tag color="green">
        Step {next.step} / {active.steps.length}
      </Tag>
    );
  } else if (next.type === "RetrySteps") {
    return <Tag color="warning">Retrying steps {next.steps.join(", ")}</Tag>;
  } else if (next.type === "ConveyerMove") {
    return <Tag color="green">Conveyer move</Tag>;
  } else if (next.type === "DetectMatrix") {
    return <Tag color="green">Detect matrix</Tag>;
  } else if (next.type === "Initialize") {
    return <Tag color="cyan">Initialize</Tag>;
  } else if (next.type === "ConfirmPlacedComponent") {
    return <Tag color="green">Confirm placed</Tag>;
  } else if (next.type === "RealignCurrent") {
    return <Tag color="green">Realign current PCB</Tag>;
  }

  return <Tag color="default">{JSON.stringify(next, null, 2)}</Tag>;
}

function ActiveProgramStepLine({
  step,
  next,
  index,
  active,
}: {
  index: number;
  step: ActiveProgramStep;
  next?: ActiveProgramNext;
  active: ActiveProgram;
}) {
  const api = useApiContext();
  const done = next?.type !== "Step" || next.step > index;

  const [modal, Context] = useModal();
  function pointXY(x: number, y: number) {
    assert(step.type === "PlaceDown");
    const nzid = step.nozzle_id;
    api.activeProgram.pcbXYPoint.mutate(x, y, nzid).then(unwrap);
  }

  async function captureXY(x: number, y: number) {
    assert(step.type === "PlaceDown");
    const nzid = step.nozzle_id;
    const image = await api.activeProgram.pcbXYCapture.mutate(x, y, nzid).then(unwrap);

    const webp = await getRawWebP(image, api);
    const src = await quickCrosshair(webp);

    modal.info({
      content: <img src={src} />,
      title: "Crosshair",
      width: 600,
    });
  }

  const style = done ? { opacity: 0.3 } : {};

  if (step.type === "PickUpFeeder") {
    return (
      <div className="flex gap-2 items-center">
        <Avatar
          className="bg-blue-300!"
          size="small"
          icon={<ArrowUpOutlined />}
        />
        <div style={style}>
          Nozzle {step.nozzle_id} from Feeder {step.feeder_id}
        </div>
      </div>
    );
  }

  if (step.type === "ScanNozzles") {
    return (
      <div className="flex gap-2 items-center">
        <Avatar
          className="bg-amber-300!"
          size="small"
          icon={<ShrinkOutlined />}
        />
        <div style={style}>Scan nozzles: {Object.keys(step.expected).join(", ")}</div>
        <div className="flex-1"></div>
      </div>
    );
  }

  if (step.type === "PlaceDown") {
    return (
      <div className="flex gap-2 items-center">
        {Context}
        <Avatar
          className="bg-red-300!"
          size="small"
          icon={<VerticalAlignBottomOutlined />}
        />
        <div style={style}>
          Place nozzle {step.nozzle_id}: {step.pcb_x};{step.pcb_y} {step.rotation}°
        </div>
        <div className="flex-1"></div>
        <Button
          onClick={() => pointXY(step.pcb_x, step.pcb_y)}
          type="link"
          size="small"
        >
          Point out
        </Button>
        <Button
          onClick={() => captureXY(step.pcb_x, step.pcb_y)}
          type="link"
          size="small"
        >
          Capture
        </Button>
      </div>
    );
  }

  return JSON.stringify(step, null, 2);
}
