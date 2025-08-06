"use client";
import { Button, Card, Descriptions, Dropdown, InputNumber, Select, Table, Tag } from "antd";
import { use, useState } from "react";
import { uniqueBy } from "remeda";
import type { ProgramDefComponent } from "@/bindings";
import { ImageRefImage } from "@/components/image-ref-image";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap } from "@/lib/api";
import { NOZZLE_AMOUNT, repeat } from "@/lib/nozzles";
import { useApi } from "@/lib/use-api";
import type { ActiveProgramProps } from "./page";

export function ActiveProgramCompile({ $, send }: ActiveProgramProps) {
  const api = $.context.api;

  const [defId, $defId] = useState<string>();
  const [amount, $amount] = useState<number>(1);

  const { data: programs } = useApi(async () => {
    const ids = await api.db.programDefs.ids.query().then(unwrap);
    const list = ids.map((id) => api.db.programDefs.get.query(id).then(unwrap));
    return Promise.all(list);
  });

  if ($.matches({ compile: "choose" })) {
    return (
      <Card className="w-2xl" title="Compile Program">
        <Descriptions
          title="Compile Overview"
          column={2}
          items={[
            {
              label: "Program",
              children: (
                <Select
                  size="small"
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
          ]}
        />

        <div className="flex justify-end mt-2">
          <Button
            type="primary"
            disabled={!$.can({ type: "next", id: defId, amount })}
            onClick={() => send({ type: "next", id: defId!, amount })}
          >
            Next
          </Button>
        </div>
      </Card>
    );
  }

  if ($.matches({ compile: "overview" })) {
    return (
      <div className="grid gap-4 w-2xl">
        <Card>
          <Descriptions
            title="Compile Overview"
            items={[
              { label: "Program", children: $.context.definition?.name },
              { label: "Placements", children: $.context.definition?.components.length },
              { label: "Fiducials", children: $.context.definition?.fiducials.length },
              { label: "Boards requested", children: $.context.amount! },
            ]}
          />
          <div className="flex justify-end mt-2">
            <Button
              disabled={!$.can({ type: "compile" })}
              onClick={() => send({ type: "compile" })}
            >
              Compile
            </Button>
          </div>
        </Card>

        <Table
          dataSource={uniqueBy($.context.definition?.components ?? [], (c) => c.id)}
          key="id"
          columns={[
            {
              title: "ID",
              dataIndex: "id",
            },
            {
              title: "Where",
              dataIndex: "id",
              render: (_id, comp: ProgramDefComponent) => {
                const where = $.context.components?.[comp.id];
                if (!where) return <Tag color="red">Unassigned</Tag>;

                if (where.in === "Feeder") {
                  return <Tag color="success">Feeder {where.feeder_id}</Tag>;
                }

                if (where.in === "Tray") {
                  return <Tag color="info">Tray {where.tray_id}</Tag>;
                }
              },
            },
            {
              title: "Assign",
              dataIndex: "id",
              render: (_id, comp: ProgramDefComponent) => (
                <AssignComponent
                  disabled={!$.can({ type: "set.feeder", componentId: comp.id })}
                  onChange={(feederId) =>
                    send({ type: "set.feeder", componentId: comp.id, feederId })
                  }
                />
              ),
            },
          ]}
        />

        <AssignedNozzles
          nozzles={$.context.nozzles!}
          onChange={(nr, nozzleDefId) => send({ type: "set.nozzle", nr, nozzleDefId })}
          disabled={!$.can({ type: "set.nozzle" })}
        />
      </div>
    );
  }

  return <pre>{JSON.stringify($.value, null, 2)}</pre>;
}

function AssignedNozzles(props: {
  nozzles: Record<number, string>;
  onChange: (nr: number, nozzleDef: string) => void;
  disabled?: boolean;
}) {
  const api = use(ApiContext);
  const { data: assigned } = useApi(
    async (nozzles: Record<number, string>) =>
      Promise.all(
        repeat(NOZZLE_AMOUNT).map(async (nr) => ({
          nr,
          def: nozzles[nr] ? await api.db.nozzleDefs.get.query(nozzles[nr]).then(unwrap) : null,
        })),
      ),
    props.nozzles,
  );

  const { data: allDefs } = useApi(async () => {
    const ids = await api.db.nozzleDefs.ids.query().then(unwrap);
    return Promise.all(ids.map((id) => api.db.nozzleDefs.get.query(id).then(unwrap)));
  });

  return (
    <Table
      dataSource={assigned}
      columns={[
        {
          title: "Nr.",
          dataIndex: "nr",
        },
        {
          title: "",
          dataIndex: ["def", "image"],
          render: (img) => <ImageRefImage ref={img} className="w-16 h-16 object-cover" />,
        },
        {
          title: "Nozzle",
          dataIndex: ["def", "name"],
        },
        {
          title: "Assign",
          dataIndex: "nr",
          render: (nr) => (
            <Dropdown
              disabled={props.disabled}
              menu={{
                items: allDefs?.map((def) => ({
                  key: def.id,
                  label: def.name,
                  onClick: () => props.onChange(nr, def.id),
                })),
              }}
            >
              <Button disabled={props.disabled} type="link">
                Assign
              </Button>
            </Dropdown>
          ),
        },
      ]}
    />
  );
}

function AssignComponent(props: { onChange: (feederId: number) => void; disabled?: boolean }) {
  return (
    <Dropdown
      disabled={props.disabled}
      menu={{
        items: [
          {
            key: "assign-feeder",
            label: "Assign to Feeder",
            children: repeat(60).map((n) => ({
              key: `feeder-${n}`,
              label: `Feeder ${n + 1}`,
              onClick: () => props.onChange(n + 1),
            })),
          },
        ],
      }}
    >
      <Button disabled={props.disabled} type="link">
        Assign
      </Button>
    </Dropdown>
  );
}
