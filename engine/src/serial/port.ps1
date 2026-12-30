# Opens a serial port on Windows and hands on what comes in there and what goes out, byte by byte. What it says goes to
# standard output in parts: a byte for the kind (see process.rs), two for the length, the lower one first, and so many
# bytes behind them. No quotation marks here: this stands on a command line.
$ErrorActionPreference = 'Stop'
$from = [Console]::OpenStandardInput()
$to = [Console]::OpenStandardOutput()
function Say([byte]$kind, [byte[]]$bytes, [int]$length) {
    $part = New-Object byte[] (3 + $length)
    $part[0] = $kind
    $part[1] = $length % 256
    $part[2] = [Math]::Floor($length / 256)
    [Array]::Copy($bytes, 0, $part, 3, $length)
    $to.Write($part, 0, $part.Length)
    $to.Flush()
}
$goes = New-Object byte[] 4096
$comes = New-Object byte[] 4096
$asked = $from.ReadAsync($goes, 0, $goes.Length)
# The ports that the program means (PLUG-01, PLUG-04), by their names, in the order of their numbers. Without one it says
# which there are.
function Meant {
    $there = @([IO.Ports.SerialPort]::GetPortNames() | Sort-Object { [long]('0' + ($_ -replace '\D')) }, { $_ })
    if ($there.Length -eq 0) { throw 'there is no serial port' }
    $what = 'name'
    if ($env:FUGATOR_NUMBER) {
        $what = 'number'
        $number = [int]$env:FUGATOR_NUMBER
        $meant = @(if ($number -ge 0) { $there | Select-Object -Skip $number -First 1 })
    } else {
        $meant = @($there | Where-Object { $_ -ceq $env:FUGATOR_PORT })
        if ($meant.Length -eq 0) { $meant = @($there | Where-Object { $_.Contains([string]$env:FUGATOR_PORT) }) }
    }
    if ($meant.Length -eq 0) { throw ('there is none of this ' + $what + ', but ' + ($there -join ', ')) }
    $meant
}
# The name is only the first that comes to mind: each that is meant is put in its place.
$port = New-Object System.IO.Ports.SerialPort 'COM1', ([int]$env:FUGATOR_BAUD), 'None', 8, 'One'
# Some computers send only to one that says that it is ready.
$port.DtrEnable = $true
$port.RtsEnable = $true
while (-not $port.IsOpen) {
    $why = $null
    try {
        foreach ($name in (Meant)) {
            try {
                $port.PortName = $name
                $port.Open()
                break
            } catch {
                if (-not $why) { $why = $_ }
            }
        }
    } catch {
        $why = $_
    }
    if (-not $port.IsOpen) {
        $why = $why.Exception.GetBaseException().Message -replace '\s+', ' '
        $why = [Text.Encoding]::UTF8.GetBytes($why)
        Say 0 $why $why.Length
        # The next attempt is due, or nobody waits for the port any more.
        if ($asked.Wait(250)) { exit }
    }
}
$name = [Text.Encoding]::UTF8.GetBytes($port.PortName)
Say 1 $name $name.Length
$line = $port.BaseStream
$heard = $line.ReadAsync($comes, 0, $comes.Length)
$written = $null
while ($true) {
    # Either the next part is asked for or the last one goes out, never both.
    $other = if ($written) { $written } else { $asked }
    if ([Threading.Tasks.Task]::WaitAny([Threading.Tasks.Task[]]@($heard, $other)) -eq 0) {
        # Without the port this fails, and with it all of this ends. The property Result would only be empty then.
        $length = $heard.GetAwaiter().GetResult()
        if ($length -eq 0) { exit }
        Say 2 $comes $length
        $heard = $line.ReadAsync($comes, 0, $comes.Length)
    } elseif ($written) {
        $written.Wait()
        $written = $null
        Say 3 @() 0
        $asked = $from.ReadAsync($goes, 0, $goes.Length)
    } else {
        $length = $asked.GetAwaiter().GetResult()
        if ($length -eq 0) { break }
        $written = $line.WriteAsync($goes, 0, $length)
    }
}
$port.Close()
