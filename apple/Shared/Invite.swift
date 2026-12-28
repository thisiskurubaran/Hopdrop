import SwiftUI

struct InviteSheet: View {
    @ObservedObject var model = Model.shared
    let invite: Invite
    @State private var choosing = false
    @State private var skipped: Set<Int> = []
    @State private var names: [Int: String] = [:]
    @State private var renaming: Int?
    @State private var name = ""
    #if os(iOS)
    /// Of the question, so that the sheet is just as tall.
    @State private var height: CGFloat = 420
    #endif

    var body: some View {
        #if os(iOS)
        Group {
            // The list scrolls by itself. The question does with very large text.
            if choosing { question } else {
                ScrollView { question.onGeometryChange(for: CGFloat.self, of: \.size.height) { height = $0 } }
                    .scrollBounceBehavior(.basedOnSize)
            }
        }
        .renaming($renaming, name: $name) { finishRenaming($0) }
        .presentationDetents(choosing ? [.large] : [.height(height)])
        .presentationBackground(Theme.canvas)
        .interactiveDismissDisabled()
        #else
        question
            .renaming($renaming, name: $name) { finishRenaming($0) }
            .presentationBackground(Theme.canvas)
            .frame(width: choosing ? 440 : 360, height: choosing ? 480 : nil)
            .interactiveDismissDisabled()
        #endif
    }

    private func finishRenaming(_ index: Int) {
        names[index] = name.isEmpty || name == original(index) ? nil : name
    }

    private var question: some View {
        let wanted = invite.files.count - skipped.count
        return VStack(spacing: 20) {
            if !choosing {
                let known = model.status.map { $0.nearby + $0.favorites + $0.paired } ?? []
                Journey(from: known.first { $0.name == invite.peer }?.icon ?? "laptopcomputer", to: model.status?.icon ?? "iphone", size: 68)
                    .padding(.top, 12)
            }
            VStack(spacing: 6) {
                Text(t(invite.summary.is_text ? "{0} wants to send text" : "{0} wants to send files", invite.peer)).type(.title).foregroundStyle(Theme.text)
                if !invite.summary.is_text && !choosing {
                    Text(names[0] ?? invite.summary.title).type(.row).foregroundStyle(Theme.text)
                    Text(count(files: invite.summary.files) + ", " + human(invite.summary.size))
                        .type(.body).foregroundStyle(Theme.second)
                }
            }
            if !invite.paired {
                Text(t("You haven’t paired with this device. Accept only if you expect this."))
                    .type(.detail).foregroundStyle(Theme.second)
            }
            if choosing { list } else if invite.files.count == 1 {
                Button(t("Rename…")) { rename(0) }.buttonStyle(.borderless).type(.row)
            } else if !invite.files.isEmpty {
                Button(t("Choose or Rename Files…")) { choose() }.buttonStyle(.borderless).type(.row)
            }
            HStack(spacing: 12) {
                Button(role: .cancel) { model.answer(invite, accept: false) } label: {
                    label(t("Decline"), keys: "esc").frame(maxWidth: .infinity)
                }
                .buttonStyle(Pill(look: .quiet))
                .keyboardShortcut(.cancelAction)
                Button { model.answer(invite, accept: true, picks: picks) } label: {
                    label(skipped.isEmpty ? t("Accept") : wanted == 1 ? t("Accept 1 File") : t("Accept {0} Files", wanted), keys: "⌘↩")
                        .frame(maxWidth: .infinity)
                }
                .buttonStyle(Pill())
                .keyboardShortcut(.agree)
                .disabled(!invite.files.isEmpty && wanted == 0)
            }
        }
        .multilineTextAlignment(.center)
        .fixedSize(horizontal: false, vertical: !choosing)
        .padding(24)
    }

    /// The Mac shows the keys too.
    private func label(_ title: String, keys: String) -> some View {
        HStack(spacing: 6) {
            Text(title)
            #if os(macOS)
            Text(verbatim: keys).font(.callout).opacity(0.7).accessibilityHidden(true)
            #endif
        }
    }

    /// Nothing special means everything, which also covers lists too long to send.
    private var picks: [[String: Any]]? {
        if skipped.isEmpty && names.isEmpty { return nil }
        return invite.files.indices.filter { !skipped.contains($0) }.map { index in
            names[index].map { ["index": index, "name": $0] } ?? ["index": index]
        }
    }

    private var list: some View {
        List {
            Button(skipped.isEmpty ? t("Select None") : t("Select All")) {
                skipped = skipped.isEmpty ? Set(invite.files.indices) : []
            }
            #if os(macOS)
            .buttonStyle(.plain)
            #endif
            .foregroundStyle(.tint).listRowBackground(Color.clear)
            ForEach(Array(invite.files.enumerated()), id: \.offset) { index, file in row(index, file).listRowBackground(Color.clear) }
        }
        .multilineTextAlignment(.leading)
        #if os(iOS)
        .listStyle(.plain).scrollContentBackground(.hidden)
        #else
        .listStyle(.bordered)
        #endif
    }

    private func row(_ index: Int, _ file: Invite.File) -> some View {
        let on = !skipped.contains(index)
        let folder = (file.path as NSString).deletingLastPathComponent
        return HStack(spacing: 12) {
            Button { if skipped.remove(index) == nil { skipped.insert(index) } } label: {
                HStack(spacing: 12) {
                    Image(systemName: on ? "checkmark.square.fill" : "square").font(.title3)
                        .foregroundStyle(on ? AnyShapeStyle(.tint) : AnyShapeStyle(Theme.outline))
                    VStack(alignment: .leading) {
                        Text(names[index] ?? original(index)).type(.row).lineLimit(2).truncationMode(.middle).foregroundStyle(Theme.text)
                        Text((folder.isEmpty ? "" : folder + ", ") + human(file.size))
                            .type(.note).foregroundStyle(Theme.second)
                    }
                    Spacer()
                }
                .contentShape(Rectangle())
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(names[index] ?? original(index))
                .accessibilityAddTraits(on ? .isSelected : [])
            }
            .buttonStyle(.plain)
            Button { rename(index) } label: {
                Label(t("Rename {0}", original(index)), systemImage: "pencil")
                    #if os(iOS)
                    .frame(width: 44, height: 44).contentShape(Rectangle())
                    #endif
            }
                .labelStyle(.iconOnly).buttonStyle(.borderless)
        }
    }

    private func original(_ index: Int) -> String { (invite.files[index].path as NSString).lastPathComponent }

    private func rename(_ index: Int) {
        name = names[index] ?? original(index)
        renaming = index
    }

    private func choose() {
        choosing = true
    }
}

private extension View {
    func renaming(_ index: Binding<Int?>, name: Binding<String>, done: @escaping (Int) -> Void) -> some View {
        alert(t("Rename File"), isPresented: Binding(
            get: { index.wrappedValue != nil }, set: { if !$0 { index.wrappedValue = nil } })) {
            TextField(t("Name"), text: name).autocorrectionDisabled()
            Button(t("Cancel"), role: .cancel) {}
            Button(t("Rename")) { [index = index.wrappedValue] in if let index { done(index) } }
        }
    }
}
