"use client";
import { Button, Card, Checkbox, Form, InputNumber, Select } from "antd";
import useModal from "antd/es/modal/useModal";
import { useRouter } from "next/navigation";
import { useEffect, useState } from "react";
import * as R from "remeda";
import type { ActiveRunCompileArgs, Feeder } from "@/bindings";
import { unwrap, useApiContext, useFn } from "@/lib/api";
import { useApi } from "@/lib/use-api";
import { RunErrorContent } from "./run-error-content";
import { RunStartComponents } from "./run-start-comps";
import { RunStartNozzles } from "./run-start-nozzles";

export default function Page() {
  const api = useApiContext();
  const router = useRouter();
  const { data: programs } = useApi(api.db.programDefs.getAll);
  const [$modal, Context] = useModal();

  const [value, $value] = useState<ActiveRunCompileArgs>({
    programId: null!,
    components: [],
    requestAmount: 1,
    rotate90: false,
    outerFlash: false,
  });


  const [feeders, $feeders] = useState<{[ulid: string]: Feeder}>({});

  async function load() {
    const feeders = await api.db.feeders.getAll.query().then(unwrap);
    $feeders(feeders)

    $value({
      ...value,
      components: Object.entries(feeders ?? {}).map(([feederId, attached]) => ({
        compDefId: attached.attached?.at(0),
        value: attached.attached?.at(1),

        in: "Feeder",
        feeder_id: attached.id,
        feeder_name: attached.name,
        feeder_namespace: attached.namespace,
      })).filter(v => !!v.compDefId),
    });
  }

  useEffect(() => void load(), []);

  const disabled = !value.programId;
  const { run: submit } = useFn(async (args: ActiveRunCompileArgs) => {
    
    const resp = await api.activeRun.compile.mutate(args);

    if ("Err" in resp) {
      $modal.error({
        content: <RunErrorContent error={resp.Err} />,
      });
    } else {
      router.push(`/active/run`);
    }
  });

  const program = programs?.find((p) => p.id === value.programId);
  return (
    <div className="grid gap-4 max-w-5xl mx-auto">
      {Context}

      <Form<ActiveRunCompileArgs>
        layout="vertical"
        onFinish={submit}
        initialValues={value}
        onValuesChange={(v) => $value({ ...value, ...v })}
      >
        <Card className="mb-4" title="Compile Program">
          <Form.Item<ActiveRunCompileArgs> label="Program" name="programId" required>
            <Select
              options={programs?.map((v) => ({
                label: v.name,
                value: v.id,
              }))}
            />
          </Form.Item>
          <Form.Item<ActiveRunCompileArgs> label="Request" name="requestAmount">
            <InputNumber min={1} />
          </Form.Item>
          <Form.Item<ActiveRunCompileArgs>
            label="Rotate 90°"
            name="rotate90"
            valuePropName="checked"
          >
            <Checkbox />
          </Form.Item>

          <Form.Item<ActiveRunCompileArgs>
            label="Outer Fiducial flash"
            name="outerFlash"
            valuePropName="checked"
          >
            <Checkbox />
          </Form.Item>
        

          <div className="flex justify-end">
            <Button disabled={disabled} type="primary" onClick={() => submit(value)}>
              Compile
            </Button>
          </div>
        </Card>
      </Form>

      <RunStartNozzles program={program} value={value} setValue={$value} />
      <RunStartComponents program={program} feeders={feeders} value={value} setValue={$value} />
    </div>
  );
}
