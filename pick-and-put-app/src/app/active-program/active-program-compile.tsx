"use client";

import { Button, Card, Checkbox, Descriptions, InputNumber, Result, Select } from "antd";
import { useState } from "react";
import { unwrap } from "@/lib/api";

import { useApi } from "@/lib/use-api";
import { ActiveProgramCompileComps } from "../active/run/start/run-start-comps";
import { ActiveProgramCompileNozzles } from "./active-program-compile-nozzles";
import type { ActiveProgramProps } from "./oldpage";

export function ActiveProgramCompile({ $, send }: ActiveProgramProps) {
  const api = $.context.api;

  const [defId, $defId] = useState<string>();
  const [amount, $amount] = useState<number>(1);
  const [rotate90, $rotate90] = useState<boolean>(false);

  const { data: programs } = useApi(async () => {
    const ids = await api.db.programDefs.ids.query().then(unwrap);
    const list = ids.map((id) => api.db.programDefs.get.query(id).then(unwrap));
    return Promise.all(list);
  });

  if ($.matches({ compile: "compile-error" })) {
    return (
      <Result
        status="500"
        title="Compiling failed"
        subTitle={
          "data" in $.context.error
            ? $.context.error.data
            : JSON.stringify($.context.error ?? "An unknown error occurred.")
        }
        extra={
          <Button type="primary" onClick={() => send({ type: "back" })}>
            Back
          </Button>
        }
      />
    );
  }

  if ($.matches({ compile: "choose" })) {
    return (
      <Card className="w-2xl">
        <Descriptions
          title="Startup"
          column={2}
          items={[
            {
              label: "Program",
              children: (
                <Select
                  size="small"
                  style={{ width: "100%" }}
                  value={defId}
                  onChange={$defId}
                  options={programs?.map((p) => ({ label: p.name, value: p.id })) ?? []}
                />
              ),
            },
            {
              label: "Amount",
              children: (
                <InputNumber
                  size="small"
                  value={amount}
                  onChange={(v) => $amount(v ?? 1)}
                  min={1}
                  max={1000}
                  step={1}
                />
              ),
            },
            {
              label: "Rotate 90°",
              children: (
                <Checkbox checked={rotate90} onChange={(v) => $rotate90(v.target.checked)} />
              ),
            },
          ]}
        />

        <div className="flex justify-end mt-2">
          <Button
            type="primary"
            disabled={!$.can({ type: "next", id: defId, amount, rotate90 })}
            onClick={() => send({ type: "next", id: defId!, amount, rotate90 })}
          >
            Next
          </Button>
        </div>
      </Card>
    );
  }

  if ($.matches({ compile: "overview" })) {
    return (
      <div className="grid gap-4 w-4xl">
        <Card>
          <Descriptions
            title="Compile Overview"
            items={[
              { label: "Program", children: $.context.definition?.name },
              { label: "Placements", children: $.context.definition?.components.length },
              { label: "Fiducials", children: $.context.definition?.fiducials.length },
              { label: "Boards requested", children: $.context.compileArgs?.requestAmount },
            ]}
          />
          <div className="flex justify-end mt-2 gap-2">
            {$.can({ type: "ignore.unassigned" }) && (
              <Button
                onClick={() => send({ type: "ignore.unassigned" })}
                variant="text"
                color="red"
              >
                Ignore unassigned
              </Button>
            )}

            <Button
              color="primary"
              variant="outlined"
              disabled={!$.can({ type: "save" })}
              onClick={() => send({ type: "save" })}
            >
              Save
            </Button>

            <Button
              type="primary"
              disabled={!$.can({ type: "compile" })}
              onClick={() => send({ type: "compile" })}
            >
              Compile
            </Button>
          </div>
        </Card>

        <ActiveProgramCompileNozzles $={$} send={send} />
        <ActiveProgramCompileComps $={$} send={send} />
      </div>
    );
  }

  return <pre>{JSON.stringify($.value, null, 2)}</pre>;
}
