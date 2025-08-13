"use client";

import { useMachine } from "@xstate/react";
import { Button, Result, Spin } from "antd";
import Link from "next/link";
import { useParams, useRouter } from "next/navigation";
import type { AnyEventObject, StateFrom } from "xstate";
import { useApiContext } from "@/lib/api";
import { ParamsOffsetXY } from "./params-offset-xy";
import { ParamsOffsetZ } from "./params-offset-z";
import { ParamsSetup } from "./params-setup";
import { ParamsSteps } from "./params-steps";
import StateMachine from "./pickup-params.sm";

export interface PickupParamsPageProps {
  $: StateFrom<typeof StateMachine>;
  send: (event: AnyEventObject) => void;
}

export default function PickupParams() {
  const router = useRouter();
  const compDefId = useParams().compid as string;
  const api = useApiContext();

  const [$, send] = useMachine(StateMachine, {
    input: {
      api,
      type: "feeder",
      compDefId,
    },
  });

  let children: React.ReactNode;
  if ($.matches("setup")) {
    children = <ParamsSetup $={$} send={send} />;
  }

  if ($.matches("offsetXY")) {
    children = <ParamsOffsetXY $={$} send={send} />;
  }

  if ($.matches("offsetZ")) {
    children = <ParamsOffsetZ $={$} send={send} />;
  }

  if ($.matches({ finished: "saving" })) {
    children = <Spin spinning />;
  }
  if ($.matches({ finished: "saved" })) {
    children = (
      <Result
        status="success"
        title="Successfully Saved"
        subTitle="Order number: 2017182818828182881 Cloud server configuration takes 1-5 minutes, please wait."
        extra={[
          <Link key="back" href={`/components/${compDefId}`}>
            <Button type="primary">Back</Button>
          </Link>,
        ]}
      />
    );
  }

  children ??= <pre>{JSON.stringify($, null, 2)}</pre>;

  return (
    <div className="grid gap-8 w-4xl">
      <ParamsSteps $={$} send={send} />
      {children}
    </div>
  );
}
