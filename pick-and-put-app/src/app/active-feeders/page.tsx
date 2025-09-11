"use client";
import { Card, Empty, Select, Table, Tag } from "antd";
import { CompDef } from "@/bindings";
import { unwrap, useApiContext } from "@/lib/api";
import { repeat } from "@/lib/nozzles";
import { useApi } from "@/lib/use-api";

interface Feeder {
  nr: number;
  component: CompDef | null;
  value: string | null;
}

export default function Page() {
  const api = useApiContext();

  const { data, loading, error } = useApi(async (): Promise<Feeder[]> => {
    const attached = await api.feeder.getAttached.query().then(unwrap);

    const values = repeat(64).map(async (nr): Promise<Feeder> => {
      const [defId, value] = attached[nr] ?? [null, null];
      return {
        nr,
        component: defId ? await api.db.compDefs.get.query(defId).then(unwrap) : null,
        value,
      };
    });

    return Promise.all(values);
  });

  const { data: programs } = useApi(api.db.programDefs.getAll);

  return (
    <div className="grid h-full w-full grid-cols-2">
      <Table<Feeder>
        dataSource={data}
        size="small"
        columns={[
          {
            title: "Feeder",
            dataIndex: "nr",
          },
          {
            title: "Component",
            dataIndex: "component",
            render: (_, row) => (
              <div className="flex gap-2">
                {row.component && <Tag>{row.component.name}</Tag>}
                {row.value && <Tag>{row.value}</Tag>}
              </div>
            ),
          },
        ]}
        pagination={false}
      />

      <Card>
        {JSON.stringify(programs)}
        <Select
          options={programs?.map((program) => ({ label: program.name, value: program.id }))}
        />
      </Card>

      {/* <Empty description="No program BOM">
        
      </Empty> */}
    </div>
  );
}
