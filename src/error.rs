//！模块作用：把[调度器可能失败的方式]写成一个类型
//! 【知识点：模块与包管理】`mod error;` 在 crate 根里声明本文件是一个模块；
//! 文件名叫什么由声明决定，`mod error;` 去找 `error.rs` 或 `error/mod.rs`。

// 【知识点：模块与包管理】`use` 把别处的名字引进本模块的作用域，省掉写全路径
// 标准库的错误 trait，实现它才算「一个正经的错误类型」
use std::error::Error;
//标准库的格式化模块，Display的实现要用它的类型
use std::fmt;

// crate:: 表示「从本 crate 的根开始」找路径
use crate::task::TaskId;
//Debug给出可打印的调试格式,Clone让错误值可以被赋值,PartialEq让错误值可以用==比较。
//derive，衍生（自动获得的），由编译器自动推导生成某些trait(接口)的派生类实现。
#[derive(Debug,Clone,PartialEq)]

pub enum SchedulerError {
    //同一个任务编号被加入两次k
    DuplicateId(TaskId),
    //调度计划里出现了一个表里没有的任务（任务不存在）
    UnknownTask(TaskId),

    //带字段的变体写成结构体的形状，使用处按字段名读
    CapacityFull{
        device:String,
        occupied:usize,
        capacity:usize,
    },
    //要求排除的时间片数量是零
    ZeroSlice
}

impl fmt::Display for SchedulerError {
    fn fmt(&self,f:&mut fmt::Formatter<'_>) -> fmt::Result {
        match self{
            SchedulerError::DuplicateId(id)=>write!(f,"任务编号{id}已经存在"),
            SchedulerError::UnknownTask(id)=>write!(f,"计划里出现了未知任务{id}"),
            SchedulerError::CapacityFull{
                device:&String,       //设备名
                occupied:&usize,      //占用容量总数
                capacity:&usize,      //容量总数
            }=>write!(f,"{device}名额已满{occupied}/{capacity}"),
            SchedulerError::ZeroSlice=>write!(f,"时间片数量为零，排不出任何计划"),
        }
    }

        }

// 【知识点：Trait】Error 是标准库给「错误类型」定的契约，它默认要求同时实现
// Display 与 Debug；实现它之后，这个错误就能被 `?` 传播、被别的错误包装
impl Error for SchedulerError {}
