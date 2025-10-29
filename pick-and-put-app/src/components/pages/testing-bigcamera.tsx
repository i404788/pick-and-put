import { CameraFilled } from "@ant-design/icons";
import { Button, Card, InputNumber } from "antd";
import { useState } from "react";
import { CaptureArgs, ImageEntry } from "@/bindings";
import { Api, unwrap } from "@/lib/api";
import { assert } from "@/lib/assert";
import { CaptureArgsController, useCaptureArgs } from "../capture-args";
import { ImageEntryComp } from "../image-ref-image";
import { Minimap } from "../minimap/minimap";
import { UseMinimapApi } from "../minimap/use-minimap";

export function TestingBigCamera({ api }: { api: Api }) {
  const [image, $image] = useState<ImageEntry>();

  const [loading, $loading] = useState(false);
  const [cArgs, $cArgs] = useCaptureArgs();
  const [x1, $x1] = useState<number>();
  const [y1, $y1] = useState<number>();
  const [x2, $x2] = useState<number>();
  const [y2, $y2] = useState<number>();

  async function submit() {
    try {
      $loading(true);
      assert(x1 !== undefined && y1 !== undefined, "Required xy1");
      assert(x2 !== undefined && y2 !== undefined, "Required xy2");
      const image = await api.camera.captureBig.query([x1, y1], [x2, y2], cArgs).then(unwrap);
      $image(image);
    } finally {
      $loading(false);
    }
  }

  const minimap = UseMinimapApi();

  return (
    <Card className="col-span-2">
      <div className="grid grid-cols-2 gap-2">
        <div className="col-span-2">
          <CaptureArgsController
            args={cArgs}
            onChange={$cArgs}
          />
        </div>

        <Button
          loading={loading}
          onClick={submit}
          disabled={!x1 || !y1 || !x2 || !y2}
          icon={<CameraFilled />}
          className="col-span-2"
        >
          Capture
        </Button>

        <div className="col-span-2">
          <Minimap minimap={minimap} />
        </div>
      </div>

      <ImageEntryComp entryId={image?.id} />
    </Card>
  );
}
