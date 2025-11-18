"use client";
import { Card, Popover, Select, Table, Tag } from "antd";
import { useState } from "react";
import * as R from "remeda";
import type { CompDef, Feeder, ProgramDef } from "@/bindings";
import { unwrap, useApiContext } from "@/lib/api";
import { useApi } from "@/lib/use-api";
import { DatabaseTable } from "@/components/db-table";

type FeederInfoRow = Feeder & {
  component: CompDef | null;
  programIds: string[];
  value: string | null;
};

export default function Page() {
  const api = useApiContext();

  const { data: attached, reload: reloadAttached } = useApi(async (): Promise<FeederInfoRow[]> => {
    const feeders = await api.db.feeders.getAll.query().then(unwrap);

    // FIXME do this on the backend
    const values = feeders.map(async (feeder): Promise<FeederInfoRow> => {
      if (!feeder.attached) {
        return {
          programIds: [],
          component: null,
          value: null,
          ...feeder,
        };
      }

      const [fpId, value] = feeder.attached;
      return {
        ...feeder,
        component: await api.db.compDefs.get.query(fpId).then(unwrap),
        programIds: await api.db.compDefs.findReferencedPrograms.query(fpId).then(unwrap),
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
      <Table
        dataSource={attached}
        size="small"
        scroll={{ y: "85svh" }}
        columns={[
          {
            title: "Name",
            dataIndex: "name",
            width: 80,
            align: "right",
          },
          {
            title: "Component",
            dataIndex: "component",
            render: (_, row) => (
              <div className="flex gap-2">
                {!row.component && <Tag color="yellow">Empty</Tag>}
                {row.component && <Tag>{row.component.name}</Tag>}
                {row.value && (
                  <Tag
                    closable
                    onClose={() => {
                      api.db.feeders.detachComponent //
                        .mutate(row.id)
                        .then(unwrap)
                        .then(reloadAttached);
                    }}
                  >
                    {row.value}
                  </Tag>
                )}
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
  attached: FeederInfoRow[];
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
              return (
                <Tag
                  closable
                  onClose={() =>
                    api.db.feeders.detachComponent //
                      .mutate(attachedTo.id)
                      .then(unwrap)
                      .then(onUpdate)
                  }
                  color="green"
                >
                  {attachedTo.name}
                </Tag>
              );
            }

            return (
              <Select
                size="small"
                showSearch
                filterOption={(input, option) =>
                  (option?.label ?? '').toLowerCase().includes(input.toLowerCase())
                }
                style={{ width: "100%" }}
                onChange={(value) => {
                  api.db.feeders.attachComponent //
                    .mutate(value, comp.id, comp.value!)
                    .then(unwrap)
                    .then(onUpdate);
                }}
                options={attached.map((v) => ({
                  label: v.name,
                  value: v.id,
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
