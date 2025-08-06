"use client";
import { Button, Card, Descriptions } from "antd";
import type { ActiveProgramProps } from "./page";

export function ActiveProgramActive({ $, send }: ActiveProgramProps) {
  const api = $.context.api;
  const active = $.context.active!;

  return (
    <div className="grid gap-4">
      <Card>
        <Descriptions
          title="Compile Overview"
          items={[
            { label: "Program", children: active.program.name },
            {
              label: "Step",
              children:
                typeof active.step === "string"
                  ? active.step
                  : `Step ${active.step.Step}/${active.steps.length}`,
            },
            { label: "Request", children: `${active.finished} / ${active.total_requested}` },
          ]}
        />

        <div className="flex justify-end mt-2">
          <Button
            disabled={!$.can({ type: "step.once" })}
            onClick={() => send({ type: "step.once" })}
          >
            Step once
          </Button>
        </div>
      </Card>
    </div>
  );
}
