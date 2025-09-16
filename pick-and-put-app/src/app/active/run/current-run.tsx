import { Card, Descriptions, InputNumber, Tag } from "antd";
import { useState } from "react";
import type { ActiveRun, ActiveRunContinues } from "@/bindings";
import { type Api, unwrap } from "@/lib/api";
import { useApiSub } from "@/lib/use-api-sub";
import { ActiveRunActions } from "./current-run-actions";
import { ActiveRunLogs } from "./current-run-logs";
import { ActiveRunSteps } from "./current-run-steps";

export function CurrentRun({ run, api }: { run: ActiveRun; api: Api }) {
  const { data: continues } = useApiSub(api.activeRun.runContinuesSub);

  const [speed, $speed] = useState(run.speedPrec);
  function submitSpeed() {
    api.activeRun.setSpeed.mutate(speed).then(unwrap);
  }

  return (
    <div className="max-w-6xl m-auto">
      <Card className="mb-4!">
        <Descriptions
          title="Compile Overview"
          items={[
            { label: "Program", children: run.program.name },
            {
              label: "Next",
              children: <ActiveRunNext run={run} />,
            },
            { label: "Request", children: `${run.finished} / ${run.totalRequested}` },
            {
              label: "Board size",
              children: `${run.program.boardSize[0]} x ${run.program.boardSize[1]}`,
            },
            {
              label: "Continuous",
              children: continues ? <Continues continues={continues} /> : null,
            },
            {
              label: "Speed",
              children: (
                <InputNumber
                  step={50}
                  min={50}
                  max={300}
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

        <ActiveRunActions
          continues={continues ?? "none"}
          run={run}
          api={api}
        />
      </Card>

      <div className="grid gap-4 grid-cols-2">
        <ActiveRunSteps
          run={run}
          api={api}
        />

        <ActiveRunLogs api={api} />
      </div>
    </div>
  );
}

export function ActiveRunNext({ run }: { run: ActiveRun }) {
  const next = run.next;
  if (next.type === "Step") {
    return (
      <Tag color="green">
        Step {next.step} / {run.steps.length}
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

function Continues({ continues }: { continues: ActiveRunContinues }) {
  if (continues === "completeAll") {
    return <Tag color="green">Complete all</Tag>;
  } else if (continues === "completeOne") {
    return <Tag color="green">Complete one</Tag>;
  } else if (continues === "none") {
    return <Tag color="red">None</Tag>;
  } else if ("step" in continues) {
    return <Tag color="yellow">Step {continues.step}</Tag>;
  }

  return <Tag color="default">{JSON.stringify(continues, null, 2)}</Tag>;
}
