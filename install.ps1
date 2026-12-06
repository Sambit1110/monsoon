param([string]$Version = $env:MONSOON_VERSION)

function Install-Monsoon {
  param([string]$Version)

  $ErrorActionPreference = 'Stop'
  [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

  if (-not $Version) {
    try {
      # Follow the redirect of /releases/latest (no rate-limited API) and take the last path part.
      $response = Invoke-WebRequest -UseBasicParsing -Uri 'https://github.com/Sambit1110/monsoon/releases/latest'
      $finalUrl = $response.BaseResponse.ResponseUri
      if (-not $finalUrl) { $finalUrl = $response.BaseResponse.RequestMessage.RequestUri }
      $Version = ([string]$finalUrl).TrimEnd('/').Split('/')[-1]
    } catch {
      $Version = $null
    }
    if (-not $Version -or $Version -eq 'latest' -or $Version -eq 'releases') {
      Write-Host "Couldn't find a Monsoon release to download." -ForegroundColor Red
      return
    }
  }

  $tmp = Join-Path ([IO.Path]::GetTempPath()) ("monsoon-" + [Guid]::NewGuid().ToString('N'))
  $binDir = Join-Path $env:LOCALAPPDATA 'Monsoon\bin'
  try {
    New-Item -ItemType Directory -Force -Path $tmp | Out-Null
    $zip = Join-Path $tmp 'monsoon.zip'
    $url = "https://github.com/Sambit1110/monsoon/releases/download/$Version/monsoon-$Version-x86_64-pc-windows-msvc.zip"
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $zip
    Expand-Archive -Path $zip -DestinationPath $tmp -Force
    New-Item -ItemType Directory -Force -Path $binDir | Out-Null
    Copy-Item -Path (Join-Path $tmp 'monsoon.exe') -Destination (Join-Path $binDir 'monsoon.exe') -Force
  } catch {
    Write-Host "Couldn't download Monsoon. Check your internet connection and try again." -ForegroundColor Red
    return
  } finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
  }

  $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
  if (-not $userPath) { $userPath = '' }
  $parts = @($userPath -split ';' | Where-Object { $_ })
  if ($parts -notcontains $binDir) {
    $newPath = (($parts + $binDir) -join ';')
    [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
  }
  if (($env:Path -split ';') -notcontains $binDir) {
    $env:Path = "$env:Path;$binDir"
  }

  Write-Host "Monsoon $Version is installed. Open a new terminal and type: monsoon --version"
}

Install-Monsoon -Version $Version
