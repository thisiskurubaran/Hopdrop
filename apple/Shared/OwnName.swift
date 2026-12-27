import SwiftUI

/// The name others see. A tap changes it.
struct OwnName: View {
    @ObservedObject var model = Model.shared
    let status: Status
    @State private var editing = false
    @State private var draft = ""

    var body: some View {
        Button { draft = status.device; editing = true } label: {
            HStack(spacing: 8) {
                Text(status.device).type(.title).foregroundStyle(Theme.text).multilineTextAlignment(.leading)
                Image(systemName: "pencil").font(.body).foregroundStyle(Theme.accent)
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(Press())
        .accessibilityLabel(status.device)
        .accessibilityHint(t("Rename"))
        .help(t("Rename"))
        .disabled(model.busy)
        .alert(t("Name"), isPresented: $editing) {
            TextField(t("Name"), text: $draft).autocorrectionDisabled()
            Button(t("Cancel"), role: .cancel) {}
            Button(t("Save")) { model.set("name", draft) }
        } message: { Text(t("Leave it empty for the usual name.")) }
    }
}
