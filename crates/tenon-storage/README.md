# tenon-storage

Tenon 框架的文件存储模块，支持本地文件系统和 S3 兼容存储。

## 功能

- **多后端支持**: 本地文件系统和 S3
- **统一接口**: 一致的存储 API
- **路径安全**: 防止目录遍历攻击
- **预签名 URL**: S3 预签名 URL 支持

## Feature Flags

```toml
[dependencies]
tenon-storage = { version = "0.1", features = ["local", "s3"] }
```

| Feature | 描述 |
|---------|------|
| `local` | 本地文件系统存储 |
| `s3` | AWS S3 兼容存储 |

## 使用方法

### 创建存储

```rust
use tenon_storage::create_storage;
use tenon_config::StorageConfig;

let config = StorageConfig {
    backend: "local".to_string(),
    path: Some("./uploads".to_string()),
    bucket: None,
    region: None,
    endpoint: None,
};

let storage = create_storage(&config).await?;
```

### 基本操作

```rust
// 上传文件
storage.put("images/photo.jpg", image_bytes).await?;

// 下载文件
let bytes = storage.get("images/photo.jpg").await?;

// 检查文件是否存在
if storage.exists("images/photo.jpg").await? {
    println!("File exists");
}

// 删除文件
storage.delete("images/photo.jpg").await?;

// 列出文件
let files = storage.list("images/").await?;
for file in files {
    println!("{}", file);
}
```

### 本地存储

```rust
use tenon_storage::LocalStorage;

// 创建本地存储
let storage = LocalStorage::new("./uploads")?;

// 上传文件
storage.put("documents/report.pdf", pdf_bytes).await?;

// 获取文件完整路径
let full_path = storage.full_path("documents/report.pdf");
```

### S3 存储

```rust
use tenon_storage::S3Storage;

// 创建 S3 存储
let storage = S3Storage::new(
    "my-bucket",
    Some("us-east-1".to_string()),
    None, // 使用默认端点
).await?;

// 健康检查
if storage.health_check().await? {
    println!("S3 bucket is accessible");
}

// 获取文件元数据
let metadata = storage.metadata("images/photo.jpg").await?;
println!("Content-Type: {:?}", metadata.content_type);
println!("Size: {:?}", metadata.content_length);
```

### 预签名 URL

```rust
use tenon_core::traits::PresignedUrlBackend;
use std::time::Duration;

// 生成下载 URL (有效期 1 小时)
let download_url = storage.presigned_get_url(
    "images/photo.jpg",
    Duration::from_secs(3600)
).await?;

// 生成上传 URL
let upload_url = storage.presigned_put_url(
    "images/new_photo.jpg",
    Duration::from_secs(300)
).await?;
```

## 存储模式示例

### 文件上传处理

```rust
use salvo::prelude::*;

#[handler]
async fn upload_file(req: &mut Request, depot: &Depot) -> Result<Json<FileResponse>> {
    let storage = depot.get::<Arc<dyn StorageBackend>>("storage")?;
    
    let file = req.file("file").await?;
    let filename = file.name().unwrap_or("unknown");
    
    // 生成唯一文件名
    let key = format!("uploads/{}/{}", 
        chrono::Utc::now().format("%Y/%m/%d"),
        uuid::Uuid::new_v4()
    );
    
    // 保存文件
    let bytes = file.bytes().await?;
    storage.put(&key, bytes.to_vec()).await?;
    
    Ok(Json(FileResponse { key }))
}
```

### 图片处理

```rust
async fn save_avatar(
    storage: &impl StorageBackend,
    user_id: i64,
    image_bytes: Vec<u8>,
) -> Result<String> {
    let key = format!("avatars/{}.jpg", user_id);
    
    // 可以在这里添加图片处理逻辑
    // let processed = resize_image(&image_bytes, 200, 200)?;
    
    storage.put(&key, image_bytes).await?;
    Ok(key)
}
```

## 配置

### 本地存储

```yaml
# config/base.yaml
storage:
  backend: "local"
  path: "./uploads"
```

### S3 存储

```yaml
# config/production.yaml
storage:
  backend: "s3"
  bucket: "my-app-uploads"
  region: "us-east-1"
  # 使用自定义端点 (如 MinIO)
  # endpoint: "http://minio:9000"
```

### 环境变量

S3 存储使用标准 AWS 环境变量：

```bash
export AWS_ACCESS_KEY_ID=your_access_key
export AWS_SECRET_ACCESS_KEY=your_secret_key
export AWS_REGION=us-east-1
```

## 安全注意事项

- 本地存储会自动清理路径，防止目录遍历攻击
- 不要将敏感文件存储在公开访问的位置
- S3 预签名 URL 应设置合理的过期时间
- 建议对上传文件进行类型和大小验证
