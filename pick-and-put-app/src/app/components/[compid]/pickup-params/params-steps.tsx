import { Steps } from "antd";
import type { PickupParamsPageProps } from "./page";

export function ParamsSteps({ $, send }: PickupParamsPageProps) {
  const steps = ["setup", "offsetXY", "offsetZ", "finished"] as const;

  return (
    <Steps
      current={steps.findIndex((s) => $.matches(s))}
      items={[
        {
          title: "Setup",
        },
        {
          title: "Offset XY",
        },
        {
          title: "Offset Z",
        },
        {
          title: "Finished",
        },
      ]}
    />
  );
}
