"use client";

import { Result, Steps } from "antd";
import { useParams } from "next/navigation";
import { useEffect, useState } from "react";
import { mergeDeep } from "remeda";
import type { Feeder, TransformXYZC, Tray } from "@/bindings";
import { type Api, useApiContext } from "@/lib/api";
import { PickupParamsSetup } from "./pickup-params-0-setup";
import { PickupParamsOffsetXY } from "./pickup-params-1-offset-xy";
import { PickupParamsOffsetZ } from "./pickup-params-2-offset-z";
import { PickupParamsSizes } from "./pickup-params-3-sizes";

export interface PickupParamsCtx {
  step: "setup" | "offsetXY" | "offsetZ" | "sizes" | "done";
  compDefId: string;
  nozzleId?: number;
  feederId?: string;

  dataFeeder?: Feeder;
  dataTray?: Tray;

  feeder?: TransformXYZC;
  params?: TransformXYZC;
}
export interface PickupParamsProps {
  api: Api;
  state: PickupParamsCtx;
  $state: (state: Partial<PickupParamsCtx>) => void;
}

const STEPS = ["setup", "offsetXY", "offsetZ", "sizes", "done"] as const;

export default function Page() {
  const params = useParams();
  const api = useApiContext();
  const [state, $state] = useState<PickupParamsCtx>({
    step: "setup",
    compDefId: String(params.compid),
  });

  const update = (value: Partial<PickupParamsCtx>) => {
    $state((prev) => mergeDeep(prev, value) as any);
  };

  return (
    <div className="grid max-w-5xl m-auto gap-8 justify-items-center">
      <Steps
        className="mb-8"
        current={STEPS.indexOf(state.step)}
        onChange={(current) => update({ step: STEPS[current] })}
        items={[
          {
            title: "Setup",
          },
          {
            title: "Offset XY",
            disabled: !state.feeder,
          },
          {
            title: "Offset Z",
            disabled: !state.feeder,
          },
          {
            title: "Sizes",
            disabled: !state.feeder,
          },
          {
            title: "Finished",
            disabled: !state.feeder,
          },
        ]}
      />

      <PageContent
        api={api}
        state={state}
        $state={update}
      />
    </div>
  );
}

function PageContent(props: PickupParamsProps) {
  if (props.state.step === "setup") {
    return <PickupParamsSetup {...props} />;
  }
  if (props.state.step === "offsetXY") {
    return <PickupParamsOffsetXY {...props} />;
  }
  if (props.state.step === "offsetZ") {
    return <PickupParamsOffsetZ {...props} />;
  }
  if (props.state.step === "sizes") {
    return <PickupParamsSizes {...props} />;
  }
  if (props.state.step === "done") {
    return (
      <Result
        status="success"
        title="Pickup Parameters Saved"
      />
    );
  }
}
