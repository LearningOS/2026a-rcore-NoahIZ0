# 实验三：进程管理（ch5）

## 一、功能总结

本实验在第 5 章的进程结构下重新实现了 sys_get_time、sys_mmap 和 sys_munmap，并实现了 spawn 系统调用和 set_priority 系统调用；同时将就绪队列的调度改为 stride 调度，使进程获得的运行时间与其优先级成正比。实现通过第 5 章基础与实验测例，并保持了对前面章节测例的兼容。

## 二、问答作业

### 1. stride 溢出时的调度结果

两个进程的 pass 都是 10，使用 8 位无符号整数保存 stride。设 p1.stride = 255，p2.stride = 250。

p2 运行一个时间片后，其 stride 计算为：

```text
250 + 10 = 260
260 mod 256 = 4
```

如果按普通的 8 位无符号比较，p2 的 stride 为 4，小于 p1 的 255，于是调度器会认为 p2 仍然更小，再次选择 p2，而不是 p1。实际上 p2 的真实 stride 已经达到理论上的 260，应当轮到 p1 执行。原因就是 stride 发生了无符号溢出回绕。

因此，不能直接用普通的大小比较；需要用考虑回绕的 stride 比较器，把接近回绕点的较大值看作较小的“落后”值，才能正确选出真正的最小 stride。

### 2. 无溢出时 max-min ≤ BigStride/2 的原因

因为每个进程的优先级都大于等于 2，所以：

```text
pass = BigStride / priority <= BigStride / 2
```

调度器每次都选择当前 stride 最小的进程。假设当前所有就绪进程的 stride 都在区间 [m, M] 内，且 M - m ≤ BigStride/2。被选中的进程 stride 为 m，它运行后增加 pass，新 stride 不超过 m + BigStride/2；其他进程的 stride 仍然不小于 m，且不超过 M ≤ m + BigStride/2。因此调度后所有进程的 stride 仍落在一个长度不超过 BigStride/2 的区间内。初始时所有进程 stride 都为 0，区间长度为 0，满足条件；由归纳可知在不溢出的情况下结论成立。

### 3. 考虑溢出的 Stride 比较器

利用 stride 的差值并处理回绕：把 `self - other` 按无符号回绕计算，如果结果的最高位为 1，说明 `self` 在回绕意义下落后于 `other`，因此 `self < other`；否则 `self > other`（题目假设两个 Stride 永远不会相等）。

```rust
use core::cmp::Ordering;

struct Stride(u64);

impl PartialOrd for Stride {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let diff = self.0.wrapping_sub(other.0);
        if diff & (1u64 << 63) != 0 {
            Some(Ordering::Less)
        } else {
            Some(Ordering::Greater)
        }
    }
}

impl PartialEq for Stride {
    fn eq(&self, other: &Self) -> bool {
        false
    }
}
```

这等价于按有符号差值判断：`wrapping_sub` 的结果最高位为 1 时视为负数。用 8 位存储、BigStride = 255 的例子检验：

- `125 - 255` 按 8 位回绕为 126，最高位为 0，因此 `125 < 255` 为 false；
- `129 - 255` 按 8 位回绕为 130，最高位为 1，因此 `129 < 255` 为 true。

这与题目给出的提示一致。对于 64 位的 `Stride`，只需把最高位换成第 63 位。这样的比较器能在 stride 回绕时保持正确的顺序，从而让最小堆选出真正的最小 stride。

## 三、荣誉准则

1. 在完成本次实验的过程（含此前学习的过程）中，我曾分别与 **以下各位** 就（与本次实验相关的）以下方面做过交流，还在代码中对应的位置以注释形式记录了具体的交流对象及内容：

   *无*

2. 此外，我也参考了 **以下资料** ，还在代码中对应的位置以注释形式记录了具体的参考来源及内容：

   *无*

3. 我独立完成了本次实验除以上方面之外的所有工作，包括代码与文档。
我清楚地知道，从以上方面获得的信息在一定程度上降低了实验难度，可能会影响起评分。

4. 我从未使用过他人的代码，不管是原封不动地复制，还是经过了某些等价转换。
我未曾也不会向他人（含此后各届同学）复制或公开我的实验代码，我有义务妥善保管好它们。
我提交至本实验的评测系统的代码，均无意于破坏或妨碍任何计算机系统的正常运转。
我清楚地知道，以上情况均为本课程纪律所禁止，若违反，对应的实验成绩将按“-100”分计。
