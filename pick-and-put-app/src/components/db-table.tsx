import { DeleteFilled, EditFilled, PlusOutlined, UploadOutlined } from "@ant-design/icons";
import { Button, Card, Popconfirm, Table } from "antd";
import type { ColumnsType } from "antd/es/table";

interface DatabaseTableProps<T = unknown> {
  title: string;
  data: T[] | undefined;
  columns: ColumnsType<T>;

  onRemove?: (id: string) => void;
  removing?: boolean;

  onEdit?: (id: string) => void;
  onCreate?: () => void;
  uploadForCreate?: boolean;
  className?: string;
}

export function DatabaseTable<T extends { id: string }>(props: DatabaseTableProps<T>) {
  return (
    <Table
      bordered
      className={props.className}
      dataSource={props.data}
      rowKey={"id"}
      pagination={false}
      size="small"
      columns={[
        ...props.columns,

        {
          width: 100,
          dataIndex: "id",
          align: "center",

          title: props.uploadForCreate ? (
            <Button onClick={() => props.onCreate?.()} icon={<UploadOutlined />}>
              Upload
            </Button>
          ) : (
            <Button onClick={() => props.onCreate?.()} icon={<PlusOutlined />}>
              Create
            </Button>
          ),

          render: (id) => (
            <div className="flex justify-center gap-2">
              <Button
                key="edit"
                type="link"
                onClick={() => props.onEdit?.(id)}
                icon={<EditFilled />}
              />

              <Popconfirm
                title="Are you sure?"
                description="Are you sure you want to delete the entry?"
                onConfirm={() => props.onRemove?.(id)}
                cancelText="No"
                okText="Yes"
              >
                <Button
                  key="remove"
                  type="link"
                  danger
                  loading={props.removing}
                  icon={<DeleteFilled />}
                />
              </Popconfirm>
            </div>
          ),
        },
      ]}
    />
  );
}
