import SwiftUI

private let rustKeywords: Set<String> = [
  "as", "async", "await", "break", "const", "continue", "crate", "dyn",
  "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in",
  "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
  "self", "Self", "static", "struct", "super", "trait", "true", "type",
  "unsafe", "use", "where", "while",
]

internal func highlightRustAttributed(_ source: String, dark: Bool) -> AttributedString {
  var result = AttributedString(source)
  let kwColor = dark ? Color(red: 0.592, green: 0.667, blue: 1.0) : Color(red: 0.157, green: 0.220, blue: 0.686)
  let tyColor = dark ? Color(red: 0.827, green: 0.651, blue: 1.0) : Color(red: 0.439, green: 0.271, blue: 0.631)
  let strColor = dark ? Color(red: 0.600, green: 0.820, blue: 0.549) : Color(red: 0.153, green: 0.427, blue: 0.196)
  let numColor = dark ? Color(red: 1.0, green: 0.588, blue: 0.565) : Color(red: 0.663, green: 0.188, blue: 0.231)
  let cmtColor = dark ? Color(red: 0.588, green: 0.604, blue: 0.643) : Color(red: 0.424, green: 0.439, blue: 0.475)

  let chars = Array(source)
  let len = chars.count
  var i = 0

  func applyColor(_ color: Color, start: Int, end: Int) {
    guard start < end else { return }
    let sIdx = source.index(source.startIndex, offsetBy: start)
    let eIdx = source.index(source.startIndex, offsetBy: end)
    if let range = Range(sIdx..<eIdx, in: result) {
      result[range].foregroundColor = color
    }
  }

  while i < len {
    let ch = chars[i]
    if ch == "/" && i + 1 < len && chars[i + 1] == "/" {
      var j = i + 2
      while j < len && chars[j] != "\n" { j += 1 }
      applyColor(cmtColor, start: i, end: j)
      i = j
    } else if ch == "/" && i + 1 < len && chars[i + 1] == "*" {
      var depth = 1
      var j = i + 2
      while j + 1 < len && depth > 0 {
        if chars[j] == "/" && chars[j + 1] == "*" {
          depth += 1
          j += 2
        } else if chars[j] == "*" && chars[j + 1] == "/" {
          depth -= 1
          j += 2
        } else {
          j += 1
        }
      }
      let end = depth == 0 ? j : len
      applyColor(cmtColor, start: i, end: end)
      i = end
    } else if ch == "\"" {
      var j = i + 1
      var esc = false
      while j < len {
        let c = chars[j]
        if esc {
          esc = false
        } else if c == "\\" {
          esc = true
        } else if c == "\"" {
          j += 1
          break
        }
        j += 1
      }
      applyColor(strColor, start: i, end: j)
      i = j
    } else if ch.isASCII && ch.isNumber {
      var j = i + 1
      while j < len && (chars[j].isLetter || chars[j].isNumber || chars[j] == "." || chars[j] == "_") {
        j += 1
      }
      applyColor(numColor, start: i, end: j)
      i = j
    } else if ch.isLetter || ch == "_" {
      var j = i + 1
      while j < len && (chars[j].isLetter || chars[j].isNumber || chars[j] == "_") {
        j += 1
      }
      let word = String(chars[i..<j])
      if rustKeywords.contains(word) {
        applyColor(kwColor, start: i, end: j)
      } else if ch.isUppercase {
        applyColor(tyColor, start: i, end: j)
      } else {
        var k = j
        while k < len && (chars[k] == " " || chars[k] == "\t") { k += 1 }
        if k < len && chars[k] == "(" {
          applyColor(kwColor, start: i, end: j)
        }
      }
      i = j
    } else {
      i += 1
    }
  }
  return result
}

internal struct EweCodeLineView: View {
  let text: String
  @Environment(\.colorScheme) private var colorScheme

  var body: some View {
    Text(highlightRustAttributed(text, dark: colorScheme == .dark))
      .font(.system(size: 13, design: .monospaced))
      .lineLimit(1)
      .fixedSize(horizontal: true, vertical: false)
  }
}

internal struct EweCodeEditorView: View {
  let node: NodeRecord
  let bridge: EventBridge
  @State private var text = ""
  @FocusState private var isFocused: Bool
  @Environment(\.colorScheme) private var colorScheme
  @Environment(\.eweSheetDraft) private var sheetDraft

  private var classTokens: [Substring] {
    (node.props[.utilityClasses]?.description ?? "").split(whereSeparator: { $0.isWhitespace })
  }

  private var isReadOnly: Bool {
    classTokens.contains("input-read-only")
  }

  private var isRust: Bool {
    classTokens.contains("editor-code-view")
  }

  private var fontSize: CGFloat {
    if classTokens.contains("editor-font-11") { return 11 }
    if classTokens.contains("editor-font-16") { return 16 }
    if classTokens.contains("editor-font-20") { return 20 }
    return 13
  }

  var body: some View {
    let dark = colorScheme == .dark
    let binding = Binding<String>(
      get: { sheetDraft?.value(for: node) ?? text },
      set: { value in
        guard !isReadOnly else { return }
        if let sheetDraft {
          sheetDraft.set(value, for: node)
        } else {
          text = value
        }
        bridge.send(.change, node: node.id, value: value)
      }
    )
    let lines = binding.wrappedValue.split(separator: "\n", omittingEmptySubsequences: false)
    let surfaceBg = dark ? Color(red: 0.09, green: 0.09, blue: 0.09) : Color.white
    let borderColor = dark ? Color(red: 0.20, green: 0.20, blue: 0.21) : Color(red: 0.87, green: 0.87, blue: 0.87)
    let gutterColor = dark ? Color(red: 0.588, green: 0.604, blue: 0.643) : Color(red: 0.424, green: 0.439, blue: 0.475)
    let activeLineBg = dark ? Color(red: 0.188, green: 0.188, blue: 0.212) : Color(red: 0.953, green: 0.953, blue: 0.953)

    ScrollView {
      HStack(alignment: .top, spacing: 8) {
        VStack(alignment: .trailing, spacing: 0) {
          ForEach(Array(lines.enumerated()), id: \.offset) { idx, _ in
            Text("\(idx + 1)")
              .font(.system(size: 12, design: .monospaced))
              .foregroundStyle(idx == 0 ? (dark ? Color.white : Color.primary) : gutterColor)
              .frame(height: 20, alignment: .trailing)
          }
        }
        .frame(minWidth: 32, alignment: .trailing)

        ZStack(alignment: .topLeading) {
          VStack(alignment: .leading, spacing: 0) {
            ForEach(Array(lines.enumerated()), id: \.offset) { idx, line in
              let lineStr = String(line)
              Text(isRust ? highlightRustAttributed(lineStr, dark: dark) : AttributedString(lineStr.isEmpty ? " " : lineStr))
                .font(.system(size: fontSize, design: .monospaced))
                .frame(maxWidth: .infinity, minHeight: 20, alignment: .leading)
                .background(idx == 0 ? activeLineBg : Color.clear)
            }
          }
          if !isReadOnly {
            TextEditor(text: binding)
              .font(.system(size: fontSize, design: .monospaced))
              .foregroundStyle(.clear)
              .scrollContentBackground(.hidden)
              .focused($isFocused)
              .opacity(0.02)
          }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
      }
      .padding(10)
    }
    .frame(minHeight: 220)
    .background(surfaceBg)
    .clipShape(RoundedRectangle(cornerRadius: 6))
    .overlay(RoundedRectangle(cornerRadius: 6).stroke(borderColor, lineWidth: 1))
    .onAppear {
      text = node.props[.value]?.description ?? ""
    }
    .onChange(of: node.props[.value]) { _, updated in
      if sheetDraft != nil {
        sheetDraft?.set(nil, for: node)
      } else {
        text = updated?.description ?? ""
      }
    }
  }
}
