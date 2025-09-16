"use client";
import { useMachine } from "@xstate/react";
import { Spin } from "antd";
import { use } from "react";
import type { AnyEventObject, StateFrom } from "xstate";
import { ApiContext } from "@/components/layouts/context-provider";
import activeProgramSm from "./active-program.sm";
import { ActiveProgramActive } from "./active-program-active";
import { ActiveProgramCompile } from "./active-program-compile";

export interface ActiveProgramProps {
  $: StateFrom<typeof activeProgramSm>;
  send: (event: AnyEventObject) => void;
}
export default function ActiveProgram() {
  const api = use(ApiContext);
  const [$, send] = useMachine(activeProgramSm, { input: { api } });

  if ($.matches("loading")) {
    return (
      <QuickLoading message={typeof $.value === "string" ? $.value : JSON.stringify($.value)} />
    );
  }

  if ($.matches("compile")) {
    return <ActiveProgramCompile $={$} send={send} />;
  }

  if ($.matches("active-program")) {
    return <ActiveProgramActive $={$} send={send} />;
  }

  return <div>Active Program</div>;
}

export function QuickLoading(props: { message?: string }) {
  return (
    <div className="flex flex-col size-full justify-center gap-4">
      <Spin />
      {props.message}
    </div>
  );
}
