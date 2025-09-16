"use client";
import { Card, Popover, Select, Table, Tag } from "antd";
import { useState } from "react";
import * as R from "remeda";
import type { CompDef, ProgramDef } from "@/bindings";
import { unwrap, useApiContext } from "@/lib/api";
import { repeat } from "@/lib/nozzles";
import { useApi } from "@/lib/use-api";

interface Feeder {
  nr: number;
  component: CompDef | null;
  programIds: string[];
  value: string | null;
}

export default function Page() {
  const api = useApiContext();

  const { data: attached, reload: reloadAttached } = useApi(async (): Promise<Feeder[]> => {
    const attached = await api.feeder.getAttached.query().then(unwrap);
    const programs = await api.db.programDefs.getAll.query().then(unwrap);

    const values = repeat(60).map(async (nr): Promise<Feeder> => {
      if (!attached[nr]) {
        return { nr, programIds: [], component: null, value: null };
      }

      const [defId, value] = attached[nr];

      return {
        nr,
        component: await api.db.compDefs.get.query(defId).then(unwrap),
        programIds: await api.db.compDefs.findReferencedPrograms.query(defId).then(unwrap),
        value,
      };
    });

    return Promise.all(values);
  });

  const [programId, $programId] = useState<string>();
  const { data: programs } = useApi(api.db.programDefs.getAll);

  const { data: program } = useApi(
    async (id) => (id ? api.db.programDefs.get.query(id) : undefined),
    programId,
  );

  return (
    <div className="grid gap-4 grid-cols-2">
      <Table<Feeder>
        dataSource={attached}
        size="small"
        scroll={{ y: "85svh" }}
        columns={[
          {
            title: "Nr",
            dataIndex: "nr",
            render: (nr: number) => nr.toString().padStart(2, "0"),
            width: 50,
            align: "right",
          },
          {
            title: "Component",
            dataIndex: "component",
            render: (_, row) => (
              <div className="flex gap-2">
                {!row.component && <Tag color="yellow">Empty</Tag>}
                {row.component && <Tag>{row.component.name}</Tag>}
                {row.value && <Tag>{row.value}</Tag>}
              </div>
            ),
          },
          {
            title: "Used",
            dataIndex: "programIds",
            render: (ids: string[], row) => {
              if (!row.component) return null;

              const programNames = ids
                .map((id) => programs?.find((p) => p.id === id)?.name || id)
                .map((name) => <li key={name}>• {name}</li>);

              return <Popover content={<ul>{programNames}</ul>}>{ids.length}x</Popover>;
            },
            width: 64,
            align: "center",
          },
        ]}
        pagination={false}
      />

      <div className="flex flex-col gap-4">
        {!program && (
          <Card title="Pick list">
            <Select
              style={{ width: "100%" }}
              placeholder="Select program"
              onSelect={$programId}
              options={
                programs?.map((p) => ({
                  label: p.name,
                  value: p.id,
                })) ?? []
              }
            />
          </Card>
        )}

        {program && attached && (
          <ProgramPickTable
            program={program}
            attached={attached}
            onUpdate={reloadAttached}
          />
        )}
      </div>
    </div>
  );
}

function ProgramPickTable({
  program,
  attached,
  onUpdate,
}: {
  program: ProgramDef;
  attached: Feeder[];
  onUpdate?: () => void;
}) {
  const api = useApiContext();

  const { data: programComps } = useApi(async (program) => {
    if (!program) return undefined;

    return Promise.all(
      R.pipe(
        program.components,
        R.uniqueBy((c) => c.id + c.value),
        R.sortBy((c) => c.id),
        R.map(async (def) => ({
          ...def,
          component: await api.db.compDefs.get.query(def.id).then(unwrap),
        })),
      ),
    );
  }, program);

  return (
    <Table
      dataSource={programComps}
      size="small"
      scroll={{ y: "85svh" }}
      columns={[
        {
          title: "Component",
          dataIndex: ["component", "name"],
          ellipsis: true,
        },
        {
          title: "Value",
          dataIndex: ["value"],
          ellipsis: true,
        },
        {
          width: 164,
          title: "",
          dataIndex: "id",
          render: (_id, comp) => {
            const attachedTo = attached.find(
              (a) => a.component?.id === comp.id && a.value === comp.value,
            );
            if (attachedTo) {
              return <Tag color="green">Feeder {attachedTo.nr}</Tag>;
            }

            return (
              <Select
                size="small"
                showSearch
                style={{ width: "100%" }}
                onChange={(value) => {
                  api.feeder.setAttached
                    .mutate(+value, comp.id, comp.value ?? null)
                    .then(unwrap)
                    .then(onUpdate);
                }}
                options={repeat(60).map((n) => ({
                  // disabled: occupiedFeeders.includes(n),
                  label: `Feeder ${n}`,
                  value: n,
                }))}
              />
            );
          },
        },
      ]}
      pagination={false}
    />
  );
}
