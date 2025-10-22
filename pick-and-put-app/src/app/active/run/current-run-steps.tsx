import {
  ArrowRightOutlined,
  ArrowUpOutlined,
  EnterOutlined,
  ShrinkOutlined,
  VerticalAlignBottomOutlined,
} from "@ant-design/icons";
import { Avatar, Button, Dropdown, Table } from "antd";
import useModal from "antd/es/modal/useModal";
import * as R from "remeda";
import { ActiveRun, ActiveRunStep, CompDef, Feeder } from "@/bindings";
import { Api, getWebP, unwrap } from "@/lib/api";
import { assert } from "@/lib/assert";
import { quickCrosshair } from "@/lib/quick-crosshair";
import { captureXY } from "./capture-xy";
import { useEffect, useState } from "react";
import Link from "next/link";

export function ActiveRunSteps({ run, api }: { run: ActiveRun; api: Api }) {
  function stepTo(step: number) {
    api.activeRun.stepTo.mutate({ step, type: "Step", ttl: null }).then(unwrap);
  }

  function stepUntil(step: number) {
    api.activeRun.runContinuesSet.mutate({ step }).then(unwrap);
  }

  const [feeders, $feeders] = useState<{ [ulid: string]: Feeder }>({});
  const [comps, $comps] = useState<{ [ulid: string]: CompDef }>({});

  async function load() {
    const feeders = await api.db.feeders.getAll.query().then(unwrap);
    const comps = await api.db.compDefs.getMany.query(feeders.map(v => (v?.attached ?? [])[0]).filter(v => !!v) as string[]).then(unwrap);
    const feederMap = Object.fromEntries(feeders.map(v => [v.id, v]));
    $feeders(feederMap)
    $comps(comps)
  }

  useEffect(() => void load(), []);

  return (
    <Table<ActiveRunStep>
      size="small"
      dataSource={run.steps}
      rowKey={(step) => run.steps.indexOf(step).toString()}
      pagination={{ pageSize: 150 }}
      columns={[
        {
          title: "#",
          dataIndex: "",
          align: "right",
          onCell: () => ({ style: { padding: 0 } }),
          render: (_, step) => (
            <Dropdown
              menu={{
                items: [
                  {
                    key: "step.set",
                    label: "Set next step here",
                    icon: <ArrowRightOutlined />,
                    onClick: () => stepTo(run.steps.indexOf(step)),
                  },
                  {
                    key: "step.before",
                    label: "Run until before step",
                    icon: <VerticalAlignBottomOutlined />,
                    onClick: () => stepUntil(run.steps.indexOf(step)),
                  },
                  {
                    key: "step.after",
                    label: "Run until after step",
                    icon: <EnterOutlined />,
                    onClick: () => stepUntil(run.steps.indexOf(step) + 1),
                  },
                ],
              }}
            >
              <Button
                variant="link"
                color="primary"
                size="small"
                onClick={() => stepTo(run.steps.indexOf(step))}
              >
                <pre>{run.steps.indexOf(step)}</pre>
              </Button>
            </Dropdown>
          ),
        },
        {
          title: "Step",
          dataIndex: "",
          render: (_, step) => (
            <ActiveProgramStepLine
              api={api}
              run={run}
              step={step}
              feeder_index={feeders}
              comp_index={comps}
              index={run.steps.indexOf(step)}
            />
          ),
        },
      ]}
      footer={(c) => (
        <div className="flex gap-2">
          <span className="text-gray-500">Total: {run.steps.length}</span>
        </div>
      )}
    />
  );
}

function ActiveProgramStepLine({
  index,
  step,
  run,
  api,
  feeder_index,
  comp_index,
}: {
  index: number;
  step: ActiveRunStep;
  run: ActiveRun;
  api: Api;
  feeder_index: { [ulid: string]: Feeder };
  comp_index: { [ulid: string]: CompDef };
}) {
  const done = run.next?.type !== "Step" || run.next.step > index;

  const [modal, Context] = useModal();
  function pointXY(x: number, y: number) {
    assert(step.type === "PlaceDown");
    const nzid = step.nozzle_id;
    api.activeRun.pcbXYPoint.mutate(x, y, nzid).then(unwrap);
  }

  async function capturePlacedownStep(x: number, y: number) {
    assert(step.type === "PlaceDown");
    const nzid = step.nozzle_id;

    captureXY({
      api,
      modal,
      nozzleId: nzid,
      x,
      y,
    });
  }

  const style = done ? { opacity: 0.3 } : {};

  if (step.type === "PickUpFeeder") {
    // FIXME: format Nozzle {id} ({type}) from {feeder_name} {comp_name}
    //
    const component_id = feeder_index[step.feeder_id]?.attached[0];
    return (
      <div className="flex gap-2 items-center">
        <Avatar
          className="bg-blue-300!"
          size="small"
          icon={<ArrowUpOutlined />}
        />
        <div style={style}>
          Nozzle {step.nozzle_id} from
          <Link href={`/feeders/${step.feeder_id}`}> {feeder_index[step.feeder_id]?.name} </Link>
          (<Link href={`/components/${component_id}`}>{comp_index[component_id]?.name}</Link> {(feeder_index[step.feeder_id]?.attached ?? [])[1]})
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
          Place nozzle {step.nozzle_id}: ({R.round(step.pcb_x, 1)}, {R.round(step.pcb_y, 1)}){" "}
          {step.rotation}°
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
          onClick={() => capturePlacedownStep(step.pcb_x, step.pcb_y)}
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
