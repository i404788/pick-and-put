import { NozzleDef } from "@/bindings";
import { ImageEntryComp } from "@/components/image-ref-image";
import { useApiContext, useFn, unwrap } from "@/lib/api";
import { CloseOutlined } from "@ant-design/icons";
import { Card, Select } from "antd";

export function ActiveNozzleCard(props: {
    nozzleId: number;
    attached?: NozzleDef;
    nozzles?: NozzleDef[];
    onCreate?: () => void;
    reload: () => void;
    className?: string;
    children?: React.ReactNode;
}) {
    const api = useApiContext();
    const { nozzleId, attached, nozzles } = props;

    const { run: setNozzleAttached } = useFn(api.nozzle.setAttached.mutate);
    const { run: clearNozzleAttached } = useFn(api.nozzle.clearAttached.mutate);

    return (
        <Card
            className={props.className}
            cover={
                <div className="aspect-square w-full place-items-center flex! justify-center">
                    {attached ? <ImageEntryComp entryId={attached?.image} /> : <CloseOutlined />}
                </div>
            }
        >
            <Select
                variant="borderless"
                style={{ width: "100%" }}
                placeholder="Select nozzle"
                value={attached?.id}
                allowClear
                onClear={async () => {
                    await clearNozzleAttached(nozzleId).then(unwrap);
                    props.reload();
                }}
                onSelect={async (val) => {
                    if (val === "create") {
                        props.onCreate?.();
                    } else if (val) {
                        await setNozzleAttached(nozzleId, val as string).then(unwrap);
                    }

                    props.reload();
                }}
                options={nozzles
                    ?.map((n) => ({
                        label: n.name,
                        value: n.id,
                    }))
                    .concat(props.onCreate ? [{ label: "Create", value: "create" }] : [])}
            />

            {props.children}
        </Card>
    );
}