param([string]$Icon)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$canvas = [Drawing.Bitmap]::new(656,1256)
$g = [Drawing.Graphics]::FromImage($canvas)
$g.SmoothingMode = 'AntiAlias'
$g.InterpolationMode = 'HighQualityBicubic'
$g.TextRenderingHint = 'AntiAliasGridFit'
$g.Clear([Drawing.Color]::FromArgb(6,6,8))
for ($j=0; $j -lt 3; $j++) {
    for($i=0; $i -lt 58; $i++){
        $q=$i/57
        $pts = [Drawing.PointF[]]::new(101)
        for ($k=0; $k -le 100; $k++){
            $x=$k/100
            $y = 820+($j*114)+($q*108)+[Math]::Sin($x*5.7+($q*1.35)+($j*1.9))*112-($x*120)
            $pts[$k]=[Drawing.PointF]::new(($x*660-2),$y)
        }
        $alpha= [int](32+155*[Math]::Pow([Math]::Abs(2*$q-1),3))
        $pen = [Drawing.Pen]::new([Drawing.Color]::FromArgb($alpha, (202-$j*26),(203-$j*23),246),1.8)
        $g.DrawLines($pen,$pts)
        $pen.Dispose()
    }
}
$logo = [Drawing.Image]::FromFile($Icon)
$g.DrawImage($logo,200,154,256,256)
$logo.Dispose()
$font=[Drawing.Font]::new('Segoe UI Semibold',82,[Drawing.FontStyle]::Regular,[Drawing.GraphicsUnit]::Pixel)
$format=[Drawing.StringFormat]::new()
$format.Alignment='Center'
$g.DrawString('Vyse',$font,[Drawing.Brushes]::White,328,417,$format)
$font.Dispose()
$font=[Drawing.Font]::new('Segoe UI Semibold',25,[Drawing.FontStyle]::Regular,[Drawing.GraphicsUnit]::Pixel)
$g.DrawString('W I N D O W S    /    2 . 0 . 6',$font,[Drawing.Brushes]::LightGray,328,535,$format)
$font.Dispose()
$g.Dispose()
$canvas.Save("$PSScriptRoot\VysePanel.png",[Drawing.Imaging.ImageFormat]::Png)
$canvas.Dispose()
