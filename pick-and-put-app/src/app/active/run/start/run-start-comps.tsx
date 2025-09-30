"use client";
import { DownOutlined } from "@ant-design/icons";
import { Button, Cascader, Dropdown, Empty, Table, Tag } from "antd";
import { useState } from "react";
import * as R from "remeda";
import type { ActiveRunCompileArgs, CompileComp, Feeder, ProgramDef } from "@/bindings";
import { useApiContext } from "@/lib/api";
import { repeat } from "@/lib/nozzles";
import { useApi } from "@/lib/use-api";

export function RunStartComponents(props: {
  program?: ProgramDef;
  value: ActiveRunCompileArgs;
  feeders: {[ulid: string]: Feeder};
  setValue: (value: ActiveRunCompileArgs) => void;
}) {
  const api = useApiContext();
  const { data: compDefs } = useApi(api.db.compDefs.getAll);
  const { data: feederMap } = useApi(() => api.db.feeders.getFeeders.query());

  const [selected, $selected] = useState<{ id: string; value?: string }[]>([]);

  const components = R.pipe(
    props.program?.components ?? [],
    R.uniqueBy((c) => c.id + c.value),
    R.map((c) => ({ ...c, def: compDefs?.find((d) => d.id === c.id) })),
    R.sortBy((c) => (c.def?.name ?? c.id) + c.value),
  );

  return (
    <Table
      size="small"
      dataSource={components}
      rowKey={(c) => c.id + c.value}
      pagination={false}
      locale={{ emptyText: <Empty className="my-24" description="No program selected yet" /> }}
      rowSelection={{
        selectedRowKeys: selected.map((s) => s.id + s.value),
        onChange: (_, entries) => {
          $selected(entries.map((c) => ({ id: c.id, value: c.value })));
        },
      }}
      columns={[
        {
          title: "Component",
          dataIndex: ["def", "name"],
          ellipsis: true,
          width: 200,
        },
        {
          title: "Value",
          dataIndex: ["value"],
          ellipsis: true,
          width: 200,
        },
        {
          title: "Found in",
          dataIndex: ["in"],
          render: (_, row) => {
            const foundIn = props.value.components.find(
              (a) => a.compDefId === row.id && a.value === row.value,
            );

            if (!foundIn || foundIn.in === "Ignore") {
              return <Tag color="default">Ignored</Tag>;
            }

            if (foundIn.in === "Feeder") {
              return <Tag color="blue">{foundIn.feeder_name}</Tag>;
            }
          },
        },
        {
          width: 164,
          title: () => (
            <Dropdown
              disabled={selected.length === 0}
              menu={{
                items: [
                  {
                    key: "ignore",
                    label: "Ignore selected",
                  },
                  {
                    key: "place",
                    label: "Only place selected",
                  },
                ],
                onClick: ({ key }) => {
                  if (key === "ignore") {
                    props.setValue({
                      ...props.value,
                      components: props.value.components.filter(
                        (c) => !selected.some((s) => s.id === c.compDefId && s.value === c.value),
                      ),
                    });
                  } else if (key === "place") {
                    props.setValue({
                      ...props.value,
                      components: props.value.components.filter((c) =>
                        selected.some((s) => s.id === c.compDefId && s.value === c.value),
                      ),
                    });
                  }

                  $selected([]);
                },
              }}
            >
              {!!selected.length && (
                <Button block type="primary" size="small">
                  {selected.length} selected
                  <DownOutlined />
                </Button>
              )}
            </Dropdown>
          ),
          dataIndex: "id",
          align: "right",
          render: (_id, comp) => (
            <Cascader
              size="small"
              showSearch
              style={{ width: "100%" }}
              onChange={([namespace, id]) => {
                console.log(`Changed  ${namespace} ${id}`)
                if (namespace === 'Ignore') {
                  props.setValue({
                    ...props.value,
                    components: props.value.components.filter(
                      (c) => c.compDefId !== comp.id || c.value !== comp.value,
                    ),
                  });
                  return;
                }

                let placed: CompileComp = {
                  compDefId: comp.id,
                  value: comp.value ?? null,
                  in: "Ignore",
                };

                let feeder = Object.values(props.feeders).find((v) => v.id == id);
                console.assert(feeder, "Mismatch in feeder selector");
                return props.setValue({
                  ...props.value,
                  components: [
                    ...props.value.components.filter(
                      (c) => c.compDefId !== comp.id || c.value !== comp.value,
                    ),
                    {
                      ...placed,
                      in: "Feeder",
                      feeder_id: id,
                      feeder_name: feeder.name,
                      feeder_namespace: feeder.namespace
                    },
                  ],
                });
              }}
              options={Object.entries(feederMap ?? []).map(([namespace, feeders]) => ({
                      value: namespace,
                      label: namespace,
                      children: Object.entries(feeders!).map(([name, id]) => ({
                        label: name,
                        value: id
                      }))
                  })).concat([
                    {
                      label: "Do not place",
                      value: "Ignore",
                    }
                  ])
                }
              // {[
              //   {
              //     label: "Feeder Front",
              //     value: "feeder-front",
              //     children: repeat(33).map((n) => ({
              //       // disabled: occupiedFeeders.includes(n),
              //       label: `Feeder ${n}`,
              //       value: n,
              //     })),
              //   },
              //   {
              //     label: "Feeder Back",
              //     value: "feeder-back",
              //     children: repeat(33).map((n) => ({
              //       // disabled: occupiedFeeders.includes(n),
              //       label: `Feeder ${n + 33}`,
              //       value: 33 + n,
              //     })),
              //   },
                
              // ]}
            />
          ),
        },
      ]}
    />
  );
}
