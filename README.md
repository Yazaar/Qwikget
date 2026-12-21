# Qwikget
> ℹ️ This app was created to learn some about Rust so don't expect perfect code even though AI tools hopefully keeps me from doing something psycho when it comes to Rust

> ℹ️ UI is heavily AI generated since I wanted to focus on learning more about Rust and not write JS/HTML/CSS


Qwikget is a small app through which you can serve videos and images. If the file is an img in that case you can only display it right now. If the file is a video you can download it with a transcode layer, which uses FFmpeg in the back.

Folders can be user specific. Each user is provided one or multiple permission strings and they only have access to the namespaces/sources that includes the permission.

## settings.json
> Username "usr" have the password "usr" and have access to the files within the sources "main" and "second".
> This file should exist next to the built rust binary, unless if you set env APP_WORK_DIR.
```json
{
    "accounts": {
        "usr": {
            "password": "$2a$12$XD9tX6GzySxfHhnXO7EOBuR2GZ1UVvneRpki646ZkzWsSYKEaGJri",
            "permissions": ["abc123"]
        }
    },
    "sources": {
        "main": {
            "path": "/home/root/quikget-files",
            "file_types": ["mp4", "mkv"],
            "permissions": ["abc123"]
        },
        "second": {
            "path": "/home/root/quikget-files-2",
            "file_types": ["mp4", "mkv"],
            "permissions": ["abc123"]
        }
    }
}
```

## Environment variables
| Variable name      | Description                                                            | Required? |
| ------------------ | ---------------------------------------------------------------------- | --------- |
| CLIENT_JWT_SECRET  | The JWT secret for signed in users                                     | Yes       |
| FFMPEG_PATH        | Custom path to ffmpeg, defaults to global "ffmpeg"                     | No        |
| APP_WORK_DIR       | App work directory if it should be based elsewhere than at binary path | No        |
