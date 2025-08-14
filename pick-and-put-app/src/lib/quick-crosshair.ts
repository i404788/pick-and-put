export async function quickCrosshair(webp: string | Blob | File): Promise<string> {
  const url = typeof webp === "string" ? webp : URL.createObjectURL(webp);

  const canvas = document.createElement("canvas");
  const ctx = canvas.getContext("2d")!;
  const img = new Image();
  img.src = url;

  return new Promise<string>((resolve) => {
    img.onload = () => {
      canvas.width = img.width;
      canvas.height = img.height;
      ctx.drawImage(img, 0, 0);
      ctx.strokeStyle = "red";
      ctx.lineWidth = 2;

      // Draw crosshair
      ctx.beginPath();
      ctx.moveTo(0, img.height / 2);
      ctx.lineTo(img.width, img.height / 2);
      ctx.moveTo(img.width / 2, 0);
      ctx.lineTo(img.width / 2, img.height);
      ctx.stroke();

      resolve(canvas.toDataURL());
    };
  });
}
