# 🤖 AI Pair Programming: From CodeWhisperer to Prompt Engineering

This module is part of the **GenAI and LLMs on AWS** series and focuses on AI-assisted development using **Amazon CodeWhisperer**, prompt engineering techniques, and practical shell scripting. Learn to treat CodeWhisperer as your AI pair programmer and unlock efficient automation workflows.

You'll explore how to guide large language models (LLMs) using effective prompts, build CLI tools, and create reusable Bash utilities with the help of CodeWhisperer CLI.

---

## 🎯 Learning Objectives

By the end of this module, you will be able to:

- ✅ Use **Amazon CodeWhisperer** for faster and smarter coding  
- ✅ Understand how LLMs leverage broad data patterns to generate code  
- ✅ Craft effective **chain-of-thought prompts** to guide model reasoning  
- ✅ Build command-line tools that separate input parsing, core logic, and execution pipeline  
- ✅ Create reusable **Bash functions** for backups, automation, and repetitive tasks  
- ✅ Translate everyday requests into CLI utilities using **CodeWhisperer CLI**  
- ✅ See CodeWhisperer in action via examples and demos  

---

## 💡 What is CodeWhisperer?

**CodeWhisperer** is an AI assistant that provides real-time code suggestions and completions as you write code. It is powered by machine learning models trained on large code datasets.

![What is CodeWhisperer](what_is_cw.gif)

---

## ⚙️ CodeWhisperer for CLI Automation

**CodeWhisperer AI** suggests CLI commands as you type. It converts natural language requests to code, integrates with major shells and emulators, and helps developers get started faster — reducing errors from typos or unfamiliarity.

![CodeWhisperer for CLI](cw_for_cli.gif)

---

## 🗂 Directory Structure

```

2.AI-Pair-Programming/
│
├── marcopolo/
│   └── A sample project that demonstrates CodeWhisperer-generated CLI tools
│
├── phrase.sh
│   └── Bash script using generated logic to process input phrases
│
├── Prompt\_Engineering.pdf
│   └── Slides/PDF covering prompt engineering best practices and theory
│
├── LLM\_codegen\_lecture.pdf
│   └── Lecture material on how LLMs generate code and the principles behind it
│
├── User-Guide-CW\.pdf
│   └── User guide for Amazon CodeWhisperer, including CLI setup and examples

```

---

## 🚀 Getting Started

### 1. Set Up CodeWhisperer CLI

- Install AWS Toolkit or use CodeWhisperer CLI via AWS CLI tools
- Refer to `User-Guide-CW.pdf` for detailed setup instructions

### 2. Explore the Demos

- Run `phrase.sh` to see a small Bash function in action
- Explore the `marcopolo/` directory for CLI utilities built with CodeWhisperer’s assistance

```bash
chmod +x phrase.sh
./phrase.sh "The quick brown fox"
```

---

## 📚 Resources

* [User Guide: CodeWhisperer CLI (`User-Guide-CW.pdf`)]()
* [Prompt Engineering Overview (`Prompt_Engineering.pdf`)]()
* [LLM Code Generation Lecture (`LLM_codegen_lecture.pdf`)]()

---

## 💡 Tip

Chain-of-thought prompting helps LLMs reveal their reasoning process. Use it to build safer and more understandable AI-generated scripts. Think step-by-step — and let the model do the same.

---
