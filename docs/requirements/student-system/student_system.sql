-- 学生成绩管理系统数据库创建脚本
-- 创建数据库
CREATE DATABASE IF NOT EXISTS student_management_system DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

USE student_management_system;

-- 创建学生表
CREATE TABLE IF NOT EXISTS student (
    学号 VARCHAR(20) NOT NULL COMMENT '学生唯一标识',
    姓名 VARCHAR(50) NOT NULL COMMENT '学生姓名',
    性别 VARCHAR(10) COMMENT '学生性别',
    出生日期 DATE COMMENT '学生出生日期',
    班级 VARCHAR(50) COMMENT '学生所在班级',
    专业 VARCHAR(100) COMMENT '学生所在专业',
    PRIMARY KEY (学号)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci COMMENT='学生表';

-- 创建课程表
CREATE TABLE IF NOT EXISTS course (
    课程号 VARCHAR(20) NOT NULL COMMENT '课程唯一标识',
    课程名 VARCHAR(100) NOT NULL COMMENT '课程名称',
    学分 INT COMMENT '课程学分',
    开课学期 VARCHAR(20) COMMENT '课程开设学期',
    PRIMARY KEY (课程号)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci COMMENT='课程表';

-- 创建成绩表
CREATE TABLE IF NOT EXISTS score (
    学号 VARCHAR(20) NOT NULL COMMENT '学生学号',
    课程号 VARCHAR(20) NOT NULL COMMENT '课程号',
    分数 DECIMAL(5,2) COMMENT '学生课程成绩',
    考试日期 DATE COMMENT '考试日期',
    PRIMARY KEY (学号, 课程号),
    FOREIGN KEY (学号) REFERENCES student(学号) ON DELETE CASCADE ON UPDATE CASCADE,
    FOREIGN KEY (课程号) REFERENCES course(课程号) ON DELETE CASCADE ON UPDATE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci COMMENT='成绩表';

-- 插入示例数据
INSERT INTO student (学号, 姓名, 性别, 出生日期, 班级, 专业) VALUES
('2021001', '张三', '男', '2000-05-15', '计算机1班', '计算机科学与技术'),
('2021002', '李四', '女', '2001-03-22', '计算机1班', '计算机科学与技术'),
('2021003', '王五', '男', '2000-08-10', '计算机2班', '软件工程'),
('2021004', '赵六', '女', '2001-11-28', '计算机2班', '软件工程'),
('2021005', '钱七', '男', '2000-12-05', '计算机1班', '计算机科学与技术');

INSERT INTO course (课程号, 课程名, 学分, 开课学期) VALUES
('CS001', '数据结构', 4, '2021-2022-1'),
('CS002', '算法设计', 3, '2021-2022-1'),
('CS003', '数据库原理', 4, '2021-2022-2'),
('CS004', '操作系统', 4, '2021-2022-2'),
('CS005', '计算机网络', 3, '2022-2023-1');

INSERT INTO score (学号, 课程号, 分数, 考试日期) VALUES
('2021001', 'CS001', 85.5, '2022-01-15'),
('2021001', 'CS002', 92.0, '2022-01-20'),
('2021001', 'CS003', 88.5, '2022-07-10'),
('2021002', 'CS001', 76.0, '2022-01-15'),
('2021002', 'CS002', 84.5, '2022-01-20'),
('2021002', 'CS003', 90.0, '2022-07-10'),
('2021003', 'CS001', 92.5, '2022-01-15'),
('2021003', 'CS002', 88.0, '2022-01-20'),
('2021003', 'CS004', 85.0, '2022-07-15'),
('2021004', 'CS001', 78.5, '2022-01-15'),
('2021004', 'CS003', 82.0, '2022-07-10'),
('2021004', 'CS004', 87.5, '2022-07-15'),
('2021005', 'CS002', 90.5, '2022-01-20'),
('2021005', 'CS003', 86.0, '2022-07-10'),
('2021005', 'CS005', 91.0, '2023-01-18');