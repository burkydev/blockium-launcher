$f='postcard\index.d.ts'
$t=Get-Content $f -Raw
$t=$t -replace ' \| \{ tag: "ads_consent_required", value: boolean \}',''
Set-Content $f -Value $t -Encoding utf8 -NoNewline
$f2='AppEvent.ts'
$t2=Get-Content $f2 -Raw
$t2=$t2 -replace ' \| \{ "type": "ads_consent_required", "payload": boolean \}',''
Set-Content $f2 -Value $t2 -Encoding utf8 -NoNewline
"ok"
