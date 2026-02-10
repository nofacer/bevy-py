import time


def on_tick():
    print("python running...")
    time.sleep(3)  # 模拟很慢的逻辑
    return "python finished"
