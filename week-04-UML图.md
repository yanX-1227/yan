# 第4周：UML建模与OOA-OOD实践 - UML图

## 一、用例图

```mermaid
%%{init: {'theme': 'base', 'themeVariables': { 'primaryColor': '#4A90D9', 'primaryTextColor': '#fff', 'primaryBorderColor': '#2C5F8D'}}}%%
graph LR
    subgraph "参与者"
        Student("学生")
        Teacher("教师")
        Librarian("图书管理员")
    end

    subgraph "用例"
        Login("登录")
        QueryBook("查询图书")
        BorrowBook("借书")
        ReturnBook("还书")
        ManageBook("管理图书")
        ManageUser("管理用户")
        ReserveBook("预约图书")
        ViewHistory("查看借阅历史")
        ViewAllRecords("查看所有借阅记录")
        CalculateFine("计算罚款")
    end

    Student --> Login & QueryBook & BorrowBook & ReturnBook & ReserveBook & ViewHistory
    Teacher --> Login & QueryBook & BorrowBook & ReturnBook & ReserveBook & ViewHistory
    Librarian --> Login & ManageBook & ViewAllRecords & ManageUser

    BorrowBook ..> QueryBook : <<include>>
    ReturnBook ..> QueryBook : <<include>>
    ReturnBook ..> CalculateFine : <<include>>
    ReserveBook -.-> BorrowBook : <<extend>>
```

## 二、借书活动图

```mermaid
%%{init: {'theme': 'base'}}%%
flowchart TB
    subgraph 用户域
        A1["用户登录系统"]
        A2["查询目标图书"]
        A3["选择要借的图书副本"]
        A6["确认借书"]
        A9["收到借书结果"]
    end

    subgraph 业务域
        B1["验证用户身份"]
        B2{"用户有效?"}
        B3["检查借阅上限"]
        B4{"未达上限?"}
        B5["查询图书副本状态"]
        B6{"图书存在?"}
        B7{"图书可借?"}
        B8["检查预约权限"]
        B9{"有预约且本人?"}
        B10["更新图书状态为已借"]
        B11["创建借阅记录"]
        B12["返回借书结果"]
    end

    A1 --> B1
    B1 --> B2
    B2 -->|否| B12
    B2 -->|是| B3
    B3 --> B4
    B4 -->|否| B12
    B4 -->|是| B5
    B5 --> B6
    B6 -->|否| B12
    B6 -->|是| B7
    B7 -->|不可借| B8
    B7 -->|可借| B10
    B8 --> B9
    B9 -->|否| B12
    B9 -->|是| B10
    B10 --> B11
    B11 --> B12
    B12 --> A6
    A6 --> A9
```

## 三、还书活动图

```mermaid
%%{init: {'theme': 'base'}}%%
flowchart TB
    subgraph 用户域
        A1["用户登录系统"]
        A2["提交还书请求"]
        A3["提供图书副本"]
        A4["确认还书"]
        A5["收到还书结果"]
    end

    subgraph 业务域
        B1["验证用户身份"]
        B2{"用户有效?"}
        B3["查询借阅记录"]
        B4{"记录存在?"}
        B5["计算罚款"]
        B6{"是否逾期?"}
        B7["更新图书状态为可借"]
        B8["创建还书记录"]
        B9["返回还书结果"]
    end

    A1 --> B1
    B1 --> B2
    B2 -->|否| B9
    B2 -->|是| B3
    B3 --> B4
    B4 -->|否| B9
    B4 -->|是| B5
    B5 --> B6
    B6 -->|是| B7
    B6 -->|否| B7
    B7 --> B8
    B8 --> B9
    B9 --> A4
    A4 --> A5
```

## 四、还书顺序图

```mermaid
%%{init: {'theme': 'base', 'themeVariables': { 'primaryColor': '#4A90D9', 'primaryTextColor': '#fff', 'primaryBorderColor': '#2C5F8D'}}}%%
sequenceDiagram
    participant U as User (学生/教师)
    participant RC as ReturnController
    participant UR as UserRepository
    participant BR as BorrowRepository
    participant FS as FineService
    participant BS as BookService

    Note over U,BS: 还书流程开始

    U->>RC: requestReturn(userId, copyId)
    activate RC

    RC->>UR: getUserById(userId)
    activate UR
    UR-->>RC: User
    deactivate UR

    alt 用户不存在或已冻结
        RC-->>U: 返回错误: 用户无效
    else 用户有效
        RC->>BR: getBorrowRecord(copyId)
        activate BR
        BR-->>RC: BorrowRecord
        deactivate BR

        alt 借阅记录不存在
            RC-->>U: 返回错误: 借阅记录不存在
        else 借阅记录存在
            RC->>FS: calculateFine(recordId)
            activate FS
            FS->>BR: getBorrowDate()
            FS-->>RC: fineAmount
            deactivate FS

            RC->>BS: updateStatus(copyId, Available)
            activate BS
            BS-->>RC: Success
            deactivate BS

            RC->>BR: createReturnRecord()
            activate BR
            BR-->>RC: ReturnRecord
            deactivate BR

            RC-->>U: 返回成功: 还书成功，罚款: fineAmount
        end
    end

    deactivate RC
    Note over U,BS: 还书流程结束
```

## 五、类图更新

```mermaid
%%{init: {'theme': 'base'}}%%
classDiagram
    %% 实体类
    class User {
        -id: Long
        -name: String
        -type: UserType
        -maxBorrowLimit: Int
        -status: UserStatus
        +canBorrow(): Boolean
    }

    class BookCopy {
        -copyId: Long
        -bookId: Long
        -status: CopyStatus
        +isAvailable(): Boolean
    }

    class BorrowRecord {
        -recordId: Long
        -userId: Long
        -copyId: Long
        -borrowDate: DateTime
        -dueDate: DateTime
        -returnDate: DateTime
        -status: RecordStatus
        +isOverdue(): Boolean
    }

    class Reservation {
        -reservationId: Long
        -userId: Long
        -copyId: Long
    }

    %% 枚举类
    class UserType {
        <<enumeration>>
        STUDENT
        TEACHER
    }

    class CopyStatus {
        <<enumeration>>
        AVAILABLE
        BORROWED
        RESERVED
        LOST
    }

    class RecordStatus {
        <<enumeration>>
        BORROWING
        RETURNED
        OVERDUE
    }

    %% 服务类
    class BookService {
        +getBookCopyById(copyId): BookCopy
        +confirmBorrow(copyId): Boolean
        +updateStatus(copyId, status): Boolean
    }

    class BorrowService {
        +requestBorrow(userId, copyId): Result
    }

    class ReturnService {
        +requestReturn(userId, copyId): Result
    }

    class FineService {
        +calculateFine(recordId): BigDecimal
        +isOverdue(borrowDate, returnDate): Boolean
    }

    class UserService {
        +getUserById(userId): User
    }

    %% 仓储类
    class UserRepository {
        +findById(id): User
    }

    class BorrowRepository {
        +save(record): BorrowRecord
        +findByCopyId(copyId): BorrowRecord
        +createReturnRecord(record): BorrowRecord
    }

    class BookRepository {
        +findById(id): Book
    }

    %% 控制类
    class BorrowController {
        +requestBorrow(request): Response
    }

    class ReturnController {
        +requestReturn(userId, copyId): Result
    }

    %% 关系
    User "1" -- "*" BorrowRecord
    BookCopy "1" -- "*" BorrowRecord

    BorrowController ..> BookService
    BorrowController ..> BorrowService
    BorrowController ..> UserService

    ReturnController ..> BookService
    ReturnController ..> ReturnService
    ReturnController ..> UserService
    ReturnController ..> FineService

    ReturnService ..> BorrowRepository
    ReturnService ..> BookService
    ReturnService ..> FineService

    BookService --> BookRepository
    BorrowService --> BorrowRepository
    UserService --> UserRepository
    FineService --> BorrowRepository
```

## 六、BorrowRecord状态图

```mermaid
stateDiagram-v2
    [*] --> BORROWING: 借书
    BORROWING --> RETURNED: 还书
    BORROWING --> OVERDUE: 超期
    OVERDUE --> RETURNED: 还书
    RETURNED --> [*]
```