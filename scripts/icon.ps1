param([Parameter(Mandatory)][string]$Destination)
# Build a multiresolution Windows icon from the same orbit geometry as the UI.
Add-Type -AssemblyName System.Drawing
$sizes = @(16,24,32,48,64,128,256)
$streams = foreach($size in $sizes){
    $bmp=[System.Drawing.Bitmap]::new($size,$size)
    $g=[System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode=[System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.ScaleTransform(($size/40.0),($size/40.0))
    $g.TranslateTransform(20,20)
    $g.RotateTransform(-36)
    $ink=[System.Drawing.ColorTranslator]::FromHtml('#6950ee')
    $pen=[System.Drawing.Pen]::new($ink,5)
    $g.DrawEllipse($pen,-12,-12,24,24)
    $pen.Width=2.2
    $g.DrawEllipse($pen,-19,-7,38,14)
    $brush=[System.Drawing.SolidBrush]::new($ink)
    $g.FillEllipse($brush,13,-4,7,7)
    $stream=[IO.MemoryStream]::new()
    $bmp.Save($stream,[System.Drawing.Imaging.ImageFormat]::Png)
    $brush.Dispose();$pen.Dispose();$g.Dispose();$bmp.Dispose()
    $stream
}
$writer=[IO.BinaryWriter]::new([IO.File]::Create($Destination))
try {
    $writer.Write([uint16]0);$writer.Write([uint16]1);$writer.Write([uint16]$sizes.Count)
    $offset=6+16*$sizes.Count
    for($i=0;$i -lt $sizes.Count;$i++){
        $dimension=[byte]($sizes[$i]%256)
        $writer.Write($dimension);$writer.Write($dimension);$writer.Write([uint16]0)
        $writer.Write([uint16]1);$writer.Write([uint16]32)
        $writer.Write([int]$streams[$i].Length);$writer.Write([int]$offset)
        $offset+=$streams[$i].Length
    }
    foreach($s in $streams){$writer.Write($s.ToArray());$s.Dispose()}
} finally {$writer.Dispose()}
