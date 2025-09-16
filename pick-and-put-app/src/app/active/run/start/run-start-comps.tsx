"use client";
import { DownOutlined } from "@ant-design/icons";
import { Button, Cascader, Dropdown, Empty, Table, Tag } from "antd";
import { useState } from "react";
import * as R from "remeda";
import type { ActiveRunCompileArgs, CompileComp, ProgramDef } from "@/bindings";
import { useApiContext } from "@/lib/api";
import { repeat } from "@/lib/nozzles";
import { useApi } from "@/lib/use-api";

export function RunStartComponents(props: {
  program?: ProgramDef;
  value: ActiveRunCompileArgs;
  setValue: (value: ActiveRunCompileArgs) => void;
}) {
  const api = useApiContext();
  const { data: compDefs } = useApi(api.db.compDefs.getAll);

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
              return <Tag color="blue">Feeder #{foundIn.feeder_id}</Tag>;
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
              onChange={(path) => {
                if (!path) {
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

                if (path[0].startsWith("feeder")) {
                  placed = {
                    ...placed,
                    in: "Feeder",
                    feeder_id: +path[1],
                  };
                }

                return props.setValue({
                  ...props.value,
                  components: [
                    ...props.value.components.filter(
                      (c) => c.compDefId !== comp.id || c.value !== comp.value,
                    ),
                    placed,
                  ],
                });
              }}
              options={[
                {
                  label: "Feeder Front",
                  value: "feeder-front",
                  children: repeat(33).map((n) => ({
                    // disabled: occupiedFeeders.includes(n),
                    label: `Feeder ${n}`,
                    value: n,
                  })),
                },
                {
                  label: "Feeder Back",
                  value: "feeder-back",
                  children: repeat(33).map((n) => ({
                    // disabled: occupiedFeeders.includes(n),
                    label: `Feeder ${n + 33}`,
                    value: 33 + n,
                  })),
                },
                {
                  label: "Do not place",
                  value: "Ignore",
                },
              ]}
            />
          ),
        },
      ]}
    />
  );
}
