# Rust 完整后端架构

一个基于Rust的完整分层后端应用，包含接口层、业务逻辑层、数据层、依赖注入、PostgreSQL+ORM、Docker、Redis、JWT认证等完整功能。

## 🏗️ 架构特性

- **分层架构**: 接口层、业务逻辑层、数据层清晰分离
- **依赖注入**: 使用Arc+Clone模式实现依赖注入
- **数据库**: PostgreSQL + SeaORM异步ORM
- **缓存**: Redis支持token黑名单和会话存储
- **认证**: JWT token认证和刷新机制
- **容器化**: Docker + Docker Compose一键部署
- **中间件**: CORS、认证、错误处理等中间件
- **日志**: 结构化日志记录
- **验证**: 请求数据验证

## 🚀 快速开始

### 环境要求

- Rust 1.75+
- Docker & Docker Compose
- PostgreSQL 15+
- Redis 7+

### 安装和运行

1. **克隆项目**
```bash
git clone <repository-url>
cd rust_backend
```

2. **配置环境变量**
```bash
cp env.example .env
# 编辑.env文件，配置数据库和Redis连接信息
```

3. **启动数据库和Redis**
```bash
docker-compose up -d postgres redis
```

4. **运行数据库迁移**
```bash
cargo run --bin migration
```

5. **启动应用**
```bash
cargo run
```

服务器将在 `http://localhost:3030` 启动。

### Docker部署

```bash
# 构建并启动所有服务
docker-compose up --build

# 后台运行
docker-compose up -d --build
```

## 📡 API端点

### 认证相关
```
POST /auth/register     # 用户注册
POST /auth/login        # 用户登录
POST /auth/refresh      # 刷新Token
POST /auth/logout       # 用户登出
```

### 用户管理 (需要认证)
```
GET    /users           # 获取用户列表
GET    /users/{id}      # 获取指定用户
PUT    /users/{id}      # 更新用户信息
DELETE /users/{id}      # 删除用户
```

### 系统
```
GET /health             # 健康检查
```

## 📝 示例请求

### 用户注册
```bash
curl -X POST http://localhost:3030/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "username": "testuser",
    "email": "test@example.com",
    "password": "password123"
  }'
```

### 用户登录
```bash
curl -X POST http://localhost:3030/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "password": "password123"
  }'
```

### 获取用户列表 (需要认证)
```bash
curl -X GET http://localhost:3030/users \
  -H "Authorization: Bearer <your-jwt-token>"
```

## 🏗️ 项目结构

```
src/
├── main.rs                 # 程序入口
├── config/                 # 配置模块
│   ├── mod.rs
│   ├── database.rs        # 数据库配置
│   └── redis.rs           # Redis配置
├── api/                   # 接口层
│   ├── mod.rs
│   ├── routes.rs          # 路由配置
│   ├── handlers/          # 处理器
│   │   ├── mod.rs
│   │   ├── user.rs
│   │   ├── auth.rs
│   │   └── health.rs
│   └── middleware/        # 中间件
│       ├── mod.rs
│       ├── auth.rs        # JWT验证
│       └── cors.rs
├── service/               # 业务逻辑层
│   ├── mod.rs
│   ├── user_service.rs
│   └── auth_service.rs
├── repository/            # 数据层
│   ├── mod.rs
│   ├── user_repository.rs
│   └── traits.rs          # Repository接口定义
├── models/                # 数据模型
│   ├── mod.rs
│   ├── user.rs
│   ├── dto.rs             # DTO定义
│   └── response.rs        # 统一响应
├── entity/                # ORM实体
│   └── mod.rs
├── migration/             # 数据库迁移
│   └── mod.rs
├── utils/                 # 工具函数
│   ├── mod.rs
│   ├── jwt.rs             # JWT工具
│   ├── password.rs        # 密码加密
│   └── redis_client.rs    # Redis客户端
└── app_state.rs           # 依赖注入容器
```

## 🛠️ 技术栈

- **Web框架**: Warp (异步、高性能)
- **数据库**: PostgreSQL + SeaORM (异步ORM)
- **缓存**: Redis
- **认证**: JWT + bcrypt密码加密
- **容器化**: Docker + Docker Compose
- **日志**: tracing + tracing-subscriber
- **验证**: validator
- **配置**: dotenv + config
- **错误处理**: anyhow + thiserror

## 🔧 开发

### 运行测试
```bash
cargo test
```

### 代码格式化
```bash
cargo fmt
```

### 代码检查
```bash
cargo clippy
```

### 数据库迁移
```bash
# 创建新迁移
cargo run --bin migration -- create <migration_name>

# 运行迁移
cargo run --bin migration -- up

# 回滚迁移
cargo run --bin migration -- down
```

## 📋 环境变量

| 变量名 | 描述 | 默认值 |
|--------|------|--------|
| `DATABASE_URL` | PostgreSQL连接字符串 | - |
| `REDIS_URL` | Redis连接字符串 | - |
| `JWT_SECRET` | JWT密钥 | - |
| `JWT_EXPIRATION_HOURS` | JWT过期时间(小时) | 24 |
| `SERVER_HOST` | 服务器主机 | 127.0.0.1 |
| `SERVER_PORT` | 服务器端口 | 3030 |
| `RUST_LOG` | 日志级别 | info |

## 🤝 贡献

欢迎提交Issue和Pull Request！

## 📄 许可证

MIT License

