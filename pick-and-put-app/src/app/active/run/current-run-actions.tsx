import { DeleteFilled } from "@ant-design/icons";
import { Button, Dropdown } from "antd";
import useModal from "antd/es/modal/useModal";
import { useRouter } from "next/navigation";
import type { JSX } from "react";
import type { ActiveRun, ActiveRunContinues, ActiveRunNext } from "@/bindings";
import { type Api, unwrap, useFn } from "@/lib/api";
import { assert } from "@/lib/assert";
import { captureXY } from "./capture-xy";

export function ActiveRunActions({
  run,
  api,
  continues,
}: {
  run: ActiveRun;
  api: Api;
  continues: ActiveRunContinues;
}) {
  const { run: stepOnce, running: steppingOnce } = useFn(() =>
    api.activeRun.stepOnce.mutate().then(unwrap),
  );
  const { run: setNext } = useFn((to: ActiveRunNext) =>
    api.activeRun.stepTo.mutate(to).then(unwrap),
  );
  const { run: setContinues } = useFn((to: ActiveRunContinues) =>
    api.activeRun.runContinuesSet.mutate(to).then(unwrap),
  );

  const router = useRouter();
  const [modal, Context] = useModal();
  const actions: JSX.Element[] = [];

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
          await stepOnce();
        },
      });
    } else {
      await stepOnce();
    }
  }

  async function confirmPlacedComponent(setConfirmed: boolean) {
    assert(run.next.type === "ConfirmPlacedComponent");

    if (setConfirmed) {
      const compDef = await api.db.compDefs.get.query(run.next.comp_def_id).then(unwrap);
      compDef.feederParams ??= {};
      compDef.feederParams.confirmed = true;
      await api.db.compDefs.set.mutate(compDef.id, compDef).then(unwrap);
    }

    await stepOnce();
  }

  async function captureImagePlacedComponent() {
    assert(run.next.type === "ConfirmPlacedComponent");
    const placed = run.steps[run.next.placedown_step];
    assert(placed.type === "PlaceDown", "Placedown step expected");

    captureXY({
      api,
      modal,
      nozzleId: placed.nozzle_id,
      x: placed.pcb_x,
      y: placed.pcb_y,
    });
  }

  const next = run.next;
  if (next.type !== "Initialize") {
    actions.push(
      <Button
        key="move"
        color="blue"
        variant="filled"
        loading={steppingOnce}
        onClick={async () => {
          await setNext({ type: "ConveyerMove" });
          await stepOnce();
        }}
      >
        Move next PCB
      </Button>,
    );
  }

  if (next.type === "Initialize") {
    actions.push(
      <Button
        key="initialize"
        color="purple"
        variant="solid"
        loading={steppingOnce}
        onClick={() => initialize()}
      >
        Initialize
      </Button>,
    );
  } else if (next.type === "DetectMatrix") {
    actions.push(
      <Button
        key="move"
        type="primary"
        loading={steppingOnce}
        onClick={() => stepOnce()}
      >
        Detect PCB matrix
      </Button>,
    );
  } else if (next.type === "ConfirmPlacedComponent") {
    actions.push(
      <Button
        key="confirm"
        color="green"
        variant="solid"
        loading={steppingOnce}
        onClick={() => confirmPlacedComponent(true)}
      >
        Confirm placed
      </Button>,
    );

    actions.push(
      <Button
        key="skip-confirm"
        variant="filled"
        color="red"
        loading={steppingOnce}
        onClick={() => confirmPlacedComponent(false)}
      >
        Skip confirm
      </Button>,
    );

    actions.push(
      <Button
        key="skip-confirm"
        variant="filled"
        color="blue"
        loading={steppingOnce}
        onClick={() => captureImagePlacedComponent()}
      >
        Capture image
      </Button>,
    );
  } else if (continues !== "none") {
    actions.push(
      <Button
        color="red"
        variant="solid"
        onClick={() => setContinues("none")}
      >
        Stop continuous
      </Button>,
    );
  } else {
    actions.push(
      <Dropdown.Button
        loading={steppingOnce}
        onClick={() => stepOnce()}
        menu={{
          onClick: (c) => setContinues(c.key as ActiveRunContinues),
          items: [
            { key: "completeAll" satisfies ActiveRunContinues, label: "Run continues" },
            { key: "completeOne" satisfies ActiveRunContinues, label: "Run one PCB" },
          ],
        }}
      >
        Step once
      </Dropdown.Button>,
    );
  }

  return (
    <div className="flex mt-6 gap-2">
      <Button
        variant="text"
        color="danger"
        icon={<DeleteFilled />}
        onClick={() => router.push("/active/run/start")}
      >
        Rebuild another run
      </Button>

      {Context}
      <div className="flex-1" />

      {actions}
    </div>
  );
}
